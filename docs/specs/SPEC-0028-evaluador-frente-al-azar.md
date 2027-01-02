# SPEC-0028: el evaluador frente al azar, y casos nuevos de sancionados

Estado: **criterio fijado, sin ejecutar** · 2027-01-02

## Evaluador recurrente
La [candidata de SPEC-0027](SPEC-0027-comites-directas-y-tres-pistas.md) no comparaba con compras del mismo tipo. Esta versión sí, y se mide sin revisión humana ([DEC-0007](../decisiones.md)): si los comités se reparten al azar, ¿salen las mismas parejas?

**Regla.** En una entidad y una familia de bien (4 primeros dígitos UNSPSC):
- una persona evaluó 5 o más concursos, y un proveedor ganó 4 o más de ellos y al menos la mitad;
- en 5 o más concursos de los mismos años que esa persona no evaluó, el proveedor ganó como mucho el 20 %.

**Medida.** `scripts/azar_evaluador.py` baraja los comités enteros entre concursos de la misma entidad, familia y año. 200 barajadas, semilla `spec0028-1`.

**Criterio, fijado antes de ejecutar.** Sigue adelante solo si se cumplen las tres:
1. hay 20 parejas reales o más;
2. son al menos el triple de la media al azar (como mucho, una de cada tres sería casualidad);
3. p ≤ 0,01.

Los umbrales no se ajustan después de ver el resultado. Ya se habían visto las parejas de la primera versión, sin familia ni años. Pasar diría que el patrón no es casualidad, **no** que haya algo indebido: un especialista que evalúa un subtipo de bien también lo produce.

## `proveedor-sancionado` v4 en meses nuevos
Cuentan solo las alertas de consorcio de procesos que no estaban en la base antes de cargar diciembre de 2026. Mismo contraste que [SPEC-0026](SPEC-0026-consorcios.md). Entra con 10 casos nuevos o más, 8 de cada 10 en pie y ninguna identidad equivocada. La candidata dio 10 en 35 meses, así que un mes dará pocos: se acumulan.
