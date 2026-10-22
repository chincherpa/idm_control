from __future__ import annotations

import struct
from unittest.mock import MagicMock

import pytest

from src.modbus_client import ModbusClient, ModbusError
from src.registers import by_key


def _float_registers(value: float) -> list[int]:
    """Pack float in zwei 16-bit Register — IDM-Konvention: Low-Word zuerst."""
    b = struct.pack(">f", value)
    hi = (b[0] << 8) | b[1]
    lo = (b[2] << 8) | b[3]
    return [lo, hi]


class _FakeResponse:
    def __init__(self, registers=None, bits=None, is_error=False):
        self.registers = registers or []
        self.bits = bits or []
        self._error = is_error

    def isError(self):
        return self._error


def _arg(call, name, pos):
    """Get argument from mock call, checking kwargs then positional."""
    if name in call.kwargs:
        return call.kwargs[name]
    return call.args[pos]


@pytest.fixture
def fake_tcp_client():
    """Ersetzt pymodbus.client.ModbusTcpClient durch ein Mock."""
    client = MagicMock()
    client.connect.return_value = True
    client.connected = True
    return client


@pytest.fixture
def modbus(monkeypatch, fake_tcp_client):
    monkeypatch.setattr(
        "src.modbus_client._make_tcp_client",
        lambda host, port, timeout: fake_tcp_client,
    )
    c = ModbusClient(host="127.0.0.1", port=502, unit=1, timeout=1.0)
    c.connect()
    yield c, fake_tcp_client
    c.close()


def test_read_float(modbus):
    c, fake = modbus
    # at_aktuell (access="R") → FC 04 Input Register
    fake.read_input_registers.return_value = _FakeResponse(
        registers=_float_registers(12.5)
    )
    reg = by_key("at_aktuell")  # addr 1000
    value = c.read(reg)
    assert value == pytest.approx(12.5)
    fake.read_input_registers.assert_called_once()
    call = fake.read_input_registers.call_args
    assert _arg(call, "address", 0) == 1000


def test_read_uint(modbus):
    c, fake = modbus
    # wp_modus @ 1501 ist access="R" → FC 04
    fake.read_input_registers.return_value = _FakeResponse(registers=[1])
    reg = by_key("wp_modus")
    assert c.read(reg) == 1


def test_read_int_negative(modbus):
    c, fake = modbus
    # bivalenzpunkt_1 @ 2146 ist access="RW" → FC 03
    fake.read_holding_registers.return_value = _FakeResponse(registers=[0xFFFF - 100 + 1])
    reg = by_key("bivalenzpunkt_1")  # dtype=int
    assert c.read(reg) == -100


def test_read_coil(modbus):
    c, fake = modbus
    fake.read_coils.return_value = _FakeResponse(bits=[True])
    reg = by_key("coil_stoerung_quittieren")
    assert c.read(reg) is True


def test_read_error_raises(modbus):
    c, fake = modbus
    # at_aktuell ist access="R" → FC 04
    fake.read_input_registers.return_value = _FakeResponse(is_error=True)
    with pytest.raises(ModbusError):
        c.read(by_key("at_aktuell"))


def test_read_many_batches(modbus):
    c, fake = modbus
    # Beide Register sind access="R" → FC 04
    responses = {
        1000: _FakeResponse(registers=_float_registers(5.0)),
        1501: _FakeResponse(registers=[1]),
    }

    def side_effect(address, count=1, device_id=1):
        return responses[address]

    fake.read_input_registers.side_effect = side_effect
    regs = [by_key("at_aktuell"), by_key("wp_modus")]
    result = c.read_many(regs)
    assert result["at_aktuell"] == pytest.approx(5.0)
    assert result["wp_modus"] == 1


def test_connect_failure_raises(monkeypatch):
    fake = MagicMock()
    fake.connect.return_value = False
    monkeypatch.setattr("src.modbus_client._make_tcp_client", lambda *a, **kw: fake)
    c = ModbusClient(host="127.0.0.1")
    with pytest.raises(ModbusError, match="Verbindung"):
        c.connect()


def test_write_float(modbus):
    c, fake = modbus
    fake.write_registers.return_value = _FakeResponse()
    reg = by_key("hka_raumsoll_normal")  # addr 2016, min 15, max 30
    c.write(reg, 21.5)
    call = fake.write_registers.call_args
    addr = _arg(call, "address", 0)
    values = _arg(call, "values", 1)
    assert addr == 2016
    assert values == _float_registers(21.5)


def test_write_uint(modbus):
    c, fake = modbus
    fake.write_register.return_value = _FakeResponse()
    reg = by_key("hka_heizgrenze")  # addr 2058, min 0, max 50
    c.write(reg, 18)
    call = fake.write_register.call_args
    assert _arg(call, "address", 0) == 2058
    assert _arg(call, "value", 1) == 18


def test_write_int_negative(modbus):
    c, fake = modbus
    fake.write_register.return_value = _FakeResponse()
    reg = by_key("bivalenzpunkt_1")  # int, min -20, max 20
    c.write(reg, -5)
    call = fake.write_register.call_args
    written = _arg(call, "value", 1)
    # -5 als WORD signed = 0xFFFB
    assert written == 0x10000 - 5


def test_write_coil(modbus):
    c, fake = modbus
    fake.write_coil.return_value = _FakeResponse()
    reg = by_key("coil_anforderung_heizen")
    c.write(reg, True)
    call = fake.write_coil.call_args
    assert _arg(call, "address", 0) == 3001
    assert _arg(call, "value", 1) is True


def test_write_below_min_raises(modbus):
    c, _ = modbus
    reg = by_key("hka_raumsoll_normal")  # min=15
    with pytest.raises(ValueError, match="min"):
        c.write(reg, 10.0)


def test_write_above_max_raises(modbus):
    c, _ = modbus
    reg = by_key("hka_heizkurve")  # max=3.5
    with pytest.raises(ValueError, match="max"):
        c.write(reg, 4.0)


def test_write_error_raises(modbus):
    c, fake = modbus
    fake.write_registers.return_value = _FakeResponse(is_error=True)
    with pytest.raises(ModbusError):
        c.write(by_key("hka_raumsoll_normal"), 20.0)


def test_write_readonly_raises(modbus):
    c, _ = modbus
    reg = by_key("at_aktuell")  # access R
    with pytest.raises(ValueError, match="nicht beschreibbar"):
        c.write(reg, 10.0)
