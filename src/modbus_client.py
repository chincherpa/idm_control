from __future__ import annotations

import struct
from typing import Any, Iterable

from pymodbus.client import ModbusTcpClient

from src.registers import Register


class ModbusError(Exception):
    """Fehler in der Modbus-Kommunikation."""


def _make_tcp_client(host: str, port: int, timeout: float):
    """Indirektion für Mocking in Tests."""
    return ModbusTcpClient(host=host, port=port, timeout=timeout)


def _registers_to_float(regs: list[int]) -> float:
    if len(regs) != 2:
        raise ModbusError(f"FLOAT braucht 2 Register, got {len(regs)}")
    # IDM Navigator sends Low-Word first: regs = [lo, hi]
    packed = struct.pack(">HH", regs[1], regs[0])
    return struct.unpack(">f", packed)[0]


def _float_to_registers(value: float) -> list[int]:
    packed = struct.pack(">f", value)
    hi, lo = struct.unpack(">HH", packed)
    # IDM Navigator expects Low-Word first
    return [lo, hi]


def _word_to_int(value: int) -> int:
    return value - 0x10000 if value >= 0x8000 else value


def _int_to_word(value: int) -> int:
    if value < 0:
        return value + 0x10000
    return value


class ModbusClient:
    def __init__(
        self,
        host: str = "192.168.178.29",
        port: int = 502,
        unit: int = 1,
        timeout: float = 5.0,
    ):
        self.host = host
        self.port = port
        self.unit = unit
        self.timeout = timeout
        self._client = None

    # -- Lifecycle -------------------------------------------------

    def connect(self) -> None:
        self._client = _make_tcp_client(self.host, self.port, self.timeout)
        ok = self._client.connect()
        if not ok:
            raise ModbusError(f"Verbindung zu {self.host}:{self.port} fehlgeschlagen")

    def close(self) -> None:
        if self._client is not None:
            try:
                self._client.close()
            except Exception:
                pass
            self._client = None

    def __enter__(self):
        self.connect()
        return self

    def __exit__(self, exc_type, exc, tb):
        self.close()

    # -- Read ------------------------------------------------------

    def read(self, reg: Register) -> Any:
        if self._client is None:
            raise ModbusError("Nicht verbunden — erst connect() aufrufen")

        if reg.dtype == "bool":
            resp = self._client.read_coils(reg.addr, count=1, device_id=self.unit)
            if resp.isError():
                raise ModbusError(f"Read-Coil Fehler bei {reg.key}@{reg.addr}")
            return bool(resp.bits[0])

        count = 2 if reg.dtype == "float" else 1
        # RO-Messwerte (access="R") liegen als Input Register (FC 04) vor,
        # Sollwerte/Betriebsarten (access="RW") als Holding Register (FC 03).
        if reg.access == "R":
            resp = self._client.read_input_registers(
                reg.addr, count=count, device_id=self.unit
            )
        else:
            resp = self._client.read_holding_registers(
                reg.addr, count=count, device_id=self.unit
            )
        if resp.isError():
            raise ModbusError(f"Read Fehler bei {reg.key}@{reg.addr}")

        if reg.dtype == "float":
            return _registers_to_float(resp.registers)
        if reg.dtype == "uint":
            return int(resp.registers[0])
        if reg.dtype == "int":
            return _word_to_int(int(resp.registers[0]))

        raise ModbusError(f"Unbekannter dtype: {reg.dtype}")

    def read_many(self, regs: Iterable[Register]) -> dict[str, Any]:
        return {r.key: self.read(r) for r in regs}

    # -- Write -----------------------------------------------------

    def write(self, reg: Register, value: Any) -> None:
        if self._client is None:
            raise ModbusError("Nicht verbunden — erst connect() aufrufen")
        if reg.access != "RW":
            raise ValueError(f"Register {reg.key} ist nicht beschreibbar (access={reg.access})")

        # Range-Check
        if reg.dtype != "bool" and reg.min is not None and value < reg.min:
            raise ValueError(f"{reg.key}: Wert {value} unter min ({reg.min})")
        if reg.dtype != "bool" and reg.max is not None and value > reg.max:
            raise ValueError(f"{reg.key}: Wert {value} über max ({reg.max})")

        if reg.dtype == "float":
            regs = _float_to_registers(float(value))
            resp = self._client.write_registers(
                reg.addr, regs, device_id=self.unit
            )
        elif reg.dtype == "uint":
            resp = self._client.write_register(
                reg.addr, int(value), device_id=self.unit
            )
        elif reg.dtype == "int":
            resp = self._client.write_register(
                reg.addr, _int_to_word(int(value)), device_id=self.unit
            )
        elif reg.dtype == "bool":
            resp = self._client.write_coil(
                reg.addr, bool(value), device_id=self.unit
            )
        else:
            raise ModbusError(f"Unbekannter dtype: {reg.dtype}")

        if resp.isError():
            raise ModbusError(f"Write Fehler bei {reg.key}@{reg.addr}")
