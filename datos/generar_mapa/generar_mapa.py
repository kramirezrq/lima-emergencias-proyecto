"""Genera datos/mapa_surco.json desde OpenStreetMap (Overpass). Solo biblioteca estándar.

Uso: python datos/generar_mapa/generar_mapa.py
Baja las vías principales de Surco y distritos vecinos, deja las intersecciones como nodos,
se queda con el mayor componente conexo y escribe el mapa en el formato de `MapaDeLima`.
Las clínicas y sus camas son simuladas.
"""
import json
import math
import urllib.parse
import urllib.request
from collections import defaultdict
from pathlib import Path

BBOX = (-12.150, -77.030, -12.060, -76.920)  # sur, oeste, norte, este
VIAS = "motorway|trunk|primary|secondary|tertiary"
VEL_KMH = {"motorway": 60, "trunk": 50, "primary": 40, "secondary": 35, "tertiary": 30}
DISTRITOS = {  # centros aproximados (lat, lon)
    "Santiago de Surco": (-12.1450, -76.9900),
    "San Borja": (-12.1000, -77.0000),
    "La Molina": (-12.0850, -76.9400),
    "Miraflores": (-12.1200, -77.0300),
    "San Isidro": (-12.0950, -77.0350),
    "Surquillo": (-12.1100, -77.0150),
}
CLINICAS = [  # nombre, lat, lon, camas (UCI, EMERG, GEN): datos simulados
    ("Clínica Sur A", -12.1380, -76.9950, (4, 10, 30)),
    ("Clínica Norte B", -12.0950, -77.0050, (6, 12, 40)),
    ("Clínica Este C", -12.0850, -76.9450, (2, 8, 20)),
    ("Clínica Costa D", -12.1200, -77.0250, (5, 9, 35)),
]
SALIDA = Path(__file__).resolve().parent.parent / "mapa_surco.json"


def consultar():
    s, o, n, e = BBOX
    q = f'[out:json][timeout:120];way["highway"~"^({VIAS})(_link)?$"]({s},{o},{n},{e});(._;>;);out body;'
    datos = urllib.parse.urlencode({"data": q}).encode()
    peticion = urllib.request.Request("https://overpass-api.de/api/interpreter", datos,
                                      {"User-Agent": "lima-emergencias-curso-ADA/0.1"})
    with urllib.request.urlopen(peticion, timeout=180) as r:
        return json.load(r)["elements"]


def distancia_m(a, b):
    f1, f2 = math.radians(a[0]), math.radians(b[0])
    df, dl = f2 - f1, math.radians(b[1] - a[1])
    h = math.sin(df / 2) ** 2 + math.cos(f1) * math.cos(f2) * math.sin(dl / 2) ** 2
    return 12742000 * math.asin(math.sqrt(h))


def tramos(elementos):
    coords = {e["id"]: (e["lat"], e["lon"]) for e in elementos if e["type"] == "node"}
    vias = [e for e in elementos if e["type"] == "way"]
    usos = defaultdict(int)
    for v in vias:
        for n in v["nodes"]:
            usos[n] += 1
    for v in vias:
        tipo = v["tags"]["highway"]
        vel = VEL_KMH[tipo.removesuffix("_link")]
        ns = [n for n in v["nodes"] if n in coords]
        inicio, largo = 0, 0.0
        for i in range(1, len(ns)):
            largo += distancia_m(coords[ns[i - 1]], coords[ns[i]])
            if usos[ns[i]] > 1 or i == len(ns) - 1:
                if ns[inicio] != ns[i] and largo > 0:
                    yield ns[inicio], ns[i], largo, vel, coords
                inicio, largo = i, 0.0


def mayor_componente(aristas):
    vecinos = defaultdict(set)
    for a, b, *_ in aristas:
        vecinos[a].add(b)
        vecinos[b].add(a)
    vistos, mejor = set(), set()
    for ini in vecinos:
        if ini in vistos:
            continue
        comp, pila = {ini}, [ini]
        while pila:
            for m in vecinos[pila.pop()] - comp:
                comp.add(m)
                pila.append(m)
        vistos |= comp
        mejor = max(mejor, comp, key=len)
    return mejor


def construir(elementos):
    todas = list(tramos(elementos))
    comp = mayor_componente(todas)
    todas = [t for t in todas if t[0] in comp and t[1] in comp]
    ids = {osm: i for i, osm in enumerate(sorted(comp))}
    coords = todas[0][4]
    nodos = [{"id": ids[o], "lat": coords[o][0], "lon": coords[o][1]} for o in sorted(comp)]
    vistas, aristas = set(), []
    for a, b, largo, vel, _ in todas:
        if (a, b) in vistas or (b, a) in vistas:
            continue
        vistas.add((a, b))
        aristas.append({"id": len(aristas), "u": ids[a], "v": ids[b], "largo_m": round(largo, 1), "vel_kmh": vel, "abierta": True})
    return nodos, aristas


def mas_cercano(nodos, punto):
    return min(nodos, key=lambda n: distancia_m((n["lat"], n["lon"]), punto))["id"]


def main():
    nodos, aristas = construir(consultar())
    zonas = [{"id": i, "nodo": mas_cercano(nodos, c), "distrito": d} for i, (d, c) in enumerate(DISTRITOS.items())]
    clinicas = [
        {"id": f"CLI-{i + 1:02d}", "nombre": nom, "nodo": mas_cercano(nodos, (lat, lon)),
         "camas": {"UCI": c[0], "EMERG": c[1], "GEN": c[2]}}
        for i, (nom, lat, lon, c) in enumerate(CLINICAS)
    ]
    mapa = {"_nota": "Generado desde OpenStreetMap; clínicas y camas simuladas.",
            "nodos": nodos, "aristas": aristas, "zonas": zonas, "clinicas": clinicas}
    SALIDA.write_text(json.dumps(mapa, ensure_ascii=False, indent=1), encoding="utf-8")
    print(f"{len(nodos)} nodos, {len(aristas)} aristas -> {SALIDA}")


if __name__ == "__main__":
    main()
