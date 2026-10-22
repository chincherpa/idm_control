from __future__ import annotations

from datetime import datetime, date, timedelta

import pandas as pd
import plotly.graph_objects as go
import streamlit as st

from src.modbus_client import ModbusClient, ModbusError
from src.registers import readable, writable, by_group
from src.history import append_row, load_month, load_range
from src.settings_diff import PendingStore, commit_all


st.set_page_config(page_title="IDM WP Dashboard", layout="wide")

# --- Session State --------------------------------------------------

if "live_values" not in st.session_state:
    st.session_state.live_values = {}
if "last_live_read_ts" not in st.session_state:
    st.session_state.last_live_read_ts = None
if "connection_error" not in st.session_state:
    st.session_state.connection_error = None
if "pending_store" not in st.session_state:
    st.session_state.pending_store = PendingStore()
if "last_commit_results" not in st.session_state:
    st.session_state.last_commit_results = []


# --- Modbus-Client (cache_resource) ---------------------------------

@st.cache_resource
def get_client() -> ModbusClient:
    return ModbusClient(host="192.168.178.29", port=502, unit=1, timeout=5.0)


def refresh_live() -> None:
    client = get_client()
    try:
        if client._client is None:
            client.connect()
        values = {}
        for reg in readable():
            try:
                values[reg.key] = client.read(reg)
            except ModbusError:
                values[reg.key] = None
        st.session_state.live_values = values
        ts = datetime.now()
        st.session_state.last_live_read_ts = ts
        st.session_state.connection_error = None
        # In Monats-CSV loggen und Historie-Cache invalidieren
        append_row(values, ts=ts)
        load_month.clear()
        load_range.clear()
    except ModbusError as e:
        st.session_state.connection_error = str(e)
        # Cache invalidieren, damit beim nächsten Mal neu verbunden wird
        get_client.clear()


# --- Header ---------------------------------------------------------

st.title("🔥 IDM Terra ML 6 Dashboard")

col_btn, col_ts, col_conn = st.columns([1, 2, 2])
with col_btn:
    if st.button("🔄 Jetzt abfragen", use_container_width=True):
        refresh_live()

with col_ts:
    ts = st.session_state.last_live_read_ts
    if ts is None:
        st.caption("Noch keine Abfrage")
    else:
        st.caption(f"Letzte Abfrage: {ts.strftime('%Y-%m-%d %H:%M:%S')}")

with col_conn:
    if st.session_state.connection_error:
        st.error(f"❌ {st.session_state.connection_error}")
    elif st.session_state.last_live_read_ts is not None:
        st.success("✅ Verbunden")

st.divider()


# --- Live-Übersicht -------------------------------------------------

st.header("📊 Live-Übersicht")


def _fmt(value, unit, options):
    if value is None:
        return "—"
    if options is not None and int(value) in options:
        return f"{options[int(value)]} ({int(value)})"
    if isinstance(value, float):
        return f"{value:.1f} {unit or ''}".strip()
    return f"{value} {unit or ''}".strip()


def _render_group(group_name: str):
    regs = [r for r in by_group(group_name) if r.access in ("R", "RW")]
    if not regs:
        return
    st.subheader(group_name)
    cols = st.columns(min(4, len(regs)))
    values = st.session_state.live_values
    for i, reg in enumerate(regs):
        with cols[i % len(cols)]:
            st.metric(
                label=reg.label,
                value=_fmt(values.get(reg.key), reg.unit, reg.options),
            )


for group in ["Außen & System", "Wärmepumpe", "Speicher", "Heizkreis A", "PV/SG"]:
    _render_group(group)

st.divider()


# --- Historie -------------------------------------------------------

st.header("📈 Historie")

zeitraum = st.radio(
    "Zeitraum",
    ["Heute", "Letzte 7 Tage", "Aktueller Monat", "Letzter Monat"],
    horizontal=True,
    key="zeitraum",
)

today = date.today()

if zeitraum == "Heute":
    df = load_range(today, today)
elif zeitraum == "Letzte 7 Tage":
    df = load_range(today - timedelta(days=6), today)
elif zeitraum == "Aktueller Monat":
    df = load_month(today)
else:  # Letzter Monat
    last = today.replace(day=1) - timedelta(days=1)
    df = load_month(last)


def _line_chart(title: str, df: pd.DataFrame, columns: list[tuple[str, str]]):
    """columns: [(spalten_name, legende_label), ...]"""
    available = [(c, l) for c, l in columns if c in df.columns]
    if df.empty or not available:
        st.info(f"{title}: keine Daten im Zeitraum.")
        return
    fig = go.Figure()
    for col, legend in available:
        fig.add_trace(go.Scatter(x=df.index, y=df[col], name=legend, mode="lines"))
    fig.update_layout(
        title=title,
        xaxis_title="Zeit",
        yaxis_title="°C" if "°C" in title or "Temp" in title else "",
        height=320,
        margin=dict(l=20, r=20, t=40, b=20),
    )
    st.plotly_chart(fig, use_container_width=True)


if df.empty:
    st.info("Keine Logs für den gewählten Zeitraum vorhanden.")
else:
    _line_chart(
        "Temperaturen",
        df,
        [
            ("at_aktuell", "Außentemp."),
            ("puffer", "Puffer"),
            ("vl_wp", "WP Vorlauf"),
            ("rl_wp", "WP Rücklauf"),
            ("hka_vl", "HKA Vorlauf"),
        ],
    )
    _line_chart(
        "Warmwasser",
        df,
        [("ww_oben", "WW oben"), ("ww_unten", "WW unten")],
    )

    # Verdichter: Ein/Aus + Tages-Laufzeit
    if "verdichter" in df.columns:
        fig = go.Figure()
        fig.add_trace(
            go.Scatter(
                x=df.index,
                y=df["verdichter"],
                name="Verdichter",
                mode="lines",
                line=dict(shape="hv"),
            )
        )
        fig.update_layout(title="Verdichter", height=260, margin=dict(l=20, r=20, t=40, b=20))
        st.plotly_chart(fig, use_container_width=True)

    _line_chart(
        "PV-Überschuss",
        df,
        [("pv_ueberschuss", "PV [W]")],
    )

st.divider()


# --- Einstellungen --------------------------------------------------

st.header("⚙️ Einstellungen (Schreibzugriff)")

if not st.session_state.live_values:
    st.warning("Bitte erst Live-Daten über **🔄 Jetzt abfragen** einlesen, "
               "damit die aktuellen Werte als Basis dienen.")
else:
    store: PendingStore = st.session_state.pending_store
    live = st.session_state.live_values

    def _render_setting(reg):
        current = live.get(reg.key)
        if current is None:
            st.caption(f"{reg.label}: kein Live-Wert verfügbar")
            return

        widget_key = f"set_{reg.key}"

        if reg.dtype == "bool":
            # Coils: zwei Checkboxen (Wert + Bestätigung)
            new_value = st.checkbox(
                f"{reg.label} (aktuell: {current})",
                value=bool(current),
                key=widget_key,
            )
            confirm = st.checkbox(
                f"↳ Ich bin sicher: {reg.label}",
                key=f"{widget_key}_confirm",
            )
            if new_value != bool(current) and confirm:
                store.stage(reg, old_value=bool(current), new_value=new_value)
            elif new_value == bool(current):
                store.discard(reg.key)
            return

        if reg.options is not None:
            labels = {code: f"{code} — {name}" for code, name in reg.options.items()}
            keys_sorted = sorted(reg.options.keys())
            default_idx = keys_sorted.index(int(current)) if int(current) in keys_sorted else 0
            selected = st.selectbox(
                f"{reg.label} (aktuell: {labels.get(int(current), current)})",
                options=keys_sorted,
                format_func=lambda k: labels[k],
                index=default_idx,
                key=widget_key,
            )
            if selected != int(current):
                store.stage(reg, old_value=int(current), new_value=int(selected))
            else:
                store.discard(reg.key)
            return

        # Numerisch (float, uint, int)
        step = 0.1 if reg.dtype == "float" else 1
        fmt = "%.1f" if reg.dtype == "float" else "%d"
        min_v = (float(reg.min) if reg.dtype == "float" else int(reg.min)) if reg.min is not None else None
        max_v = (float(reg.max) if reg.dtype == "float" else int(reg.max)) if reg.max is not None else None
        raw_value = float(current) if reg.dtype == "float" else int(current)
        widget_value = raw_value
        if min_v is not None and widget_value < min_v:
            widget_value = min_v
        if max_v is not None and widget_value > max_v:
            widget_value = max_v
        new_value = st.number_input(
            f"{reg.label}{(' [' + reg.unit + ']') if reg.unit else ''} (aktuell: {current})",
            value=widget_value,
            min_value=min_v,
            max_value=max_v,
            step=step,
            format=fmt,
            key=widget_key,
        )
        # Vergleich robust: numerisches Rundungsverhalten
        if reg.dtype == "float":
            changed = abs(float(new_value) - float(current)) > 1e-6
            typed_new = float(new_value)
        else:
            changed = int(new_value) != int(current)
            typed_new = int(new_value)
        if changed:
            store.stage(reg, old_value=current, new_value=typed_new)
        else:
            store.discard(reg.key)

    groups_ordered = ["System", "Heizkreis A", "Kühlen HK A", "Bivalenz/Solar", "Coils"]
    settings_cols = st.columns(3)
    col_idx = 0
    for group in groups_ordered:
        regs_in_group = [r for r in writable() if r.group == group]
        if not regs_in_group:
            continue
        with settings_cols[col_idx % 3]:
            with st.expander(f"📋 {group}", expanded=(group == "Heizkreis A")):
                for reg in regs_in_group:
                    _render_setting(reg)
        col_idx += 1

st.divider()


# --- Pending-Panel --------------------------------------------------

store: PendingStore = st.session_state.pending_store

if not store.is_empty():
    st.header("📝 Anstehende Änderungen")

    pending = store.get_all()
    display_rows = [
        {"Parameter": pc.register.label, "Aktuell": pc.old_value, "Neu": pc.new_value}
        for pc in pending
    ]
    st.dataframe(display_rows, hide_index=True, use_container_width=True)

    # Einzelnes Verwerfen (eine Zeile pro Change, kein spaltiges Layout)
    for pc in pending:
        if st.button(f"✕ Verwerfen: {pc.register.label}", key=f"discard_{pc.register.key}"):
            store.discard(pc.register.key)
            st.rerun()

    # Bulk-Actions
    st.markdown("---")
    force_flag = st.checkbox(
        "Auch bei extern geänderten Werten überschreiben",
        key="force_external",
        value=False,
    )
    col_ok, col_cancel = st.columns(2)
    with col_ok:
        if st.button("✅ Alle übernehmen", type="primary", use_container_width=True):
            try:
                client = get_client()
                if client._client is None:
                    client.connect()
                results = commit_all(store, client, force_external=force_flag)
                st.session_state.last_commit_results = results
                # Live-Werte refreshen nach Write
                refresh_live()
                st.rerun()
            except ModbusError as e:
                st.error(f"Verbindungsfehler: {e}")
                get_client.clear()
    with col_cancel:
        if st.button("✖ Alle verwerfen", use_container_width=True):
            store.discard_all()
            st.rerun()


# --- Commit-Resultate (nach rerun sichtbar) ---

if st.session_state.last_commit_results:
    st.header("📤 Commit-Resultate")
    for r in st.session_state.last_commit_results:
        icon = {
            "ok": "✅",
            "skipped_equal": "➖",
            "external_change": "⚠️",
            "error": "❌",
        }.get(r.status, "❓")
        label = f"{icon} **{r.register.label}**: {r.old_value} → {r.new_value}"
        if r.message:
            label += f" — _{r.message}_"
        st.markdown(label)
    if st.button("Resultate schließen"):
        st.session_state.last_commit_results = []
        st.rerun()
