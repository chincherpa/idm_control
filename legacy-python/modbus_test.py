from pymodbus.client import ModbusTcpClient
import struct

client = ModbusTcpClient('192.168.178.29', port=502)
client.connect()

# FLOAT lesen (2 Register = 32bit, FC4 Input Registers, Low-Word zuerst laut IDM Doku)
def read_float(addr):
    r = client.read_input_registers(addr, count=2, device_id=1)
    if r.isError():
        raise RuntimeError(f"Modbus error at addr {addr}: {r}")
    return struct.unpack('>f', struct.pack('>HH', r.registers[1], r.registers[0]))[0]

def read_uint_input(addr):
    r = client.read_input_registers(addr, count=1, device_id=1)
    if r.isError():
        raise RuntimeError(f"Modbus error at addr {addr}: {r}")
    return r.registers[0]

def read_uint_holding(addr):
    r = client.read_holding_registers(addr, count=1, device_id=1)
    if r.isError():
        raise RuntimeError(f"Modbus error at holding addr {addr}: {r}")
    return r.registers[0]

# Temperaturen (korrekte Adressen laut PDF Nav 1.7)
print(f"Außen:       {read_float(1000):.1f}°C")
print(f"WP-Vorlauf:  {read_float(1002):.1f}°C")
print(f"WP-Rücklauf: {read_float(1008):.1f}°C")
print(f"WW-Speicher: {read_float(1012):.1f}°C")
print(f"HK(A) VL:    {read_float(1016):.1f}°C")
print(f"Luftansaug:  {read_float(1048):.1f}°C")
print(f"Außen Ø:     {read_float(1060):.1f}°C")

# Betriebsart System (Nutzer-Einstellung, Holding-Register 2000, FC03)
sys_modus = {0: "AUS", 1: "Automatik", 2: "Nur Warmwasser", 3: "Einmalige BW-Ladung"}
print(f"System:      {sys_modus.get(read_uint_holding(2000), '?')}")

# Aktive Betriebsart WP (Input-Register 1501, FC04)
wp_modus = {0: "Aus", 1: "Heizen", 2: "Kühlen", 4: "Vorrang", 8: "Abtauen"}
print(f"WP:          {wp_modus.get(read_uint_input(1501), '?')}")

client.close()
