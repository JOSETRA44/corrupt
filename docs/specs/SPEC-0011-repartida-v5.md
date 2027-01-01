# SPEC-0011: `fraccionamiento-repartido` v5: temas sin objeto más estrictos y de 2 a 6 proveedores

Estado: en medición · 2027-01-01 · Sigue a [SPEC-0010](SPEC-0010-repartida-mas-proveedores.md), que fue negativa

## Problema
SPEC-0010 mostró que las celdas de 4 a 6 proveedores sostienen la pregunta en solo 36 de 50. 11 de los 14 fallos eran temas sin objeto que la lista `sin_objeto` no reconocía («reactivos», «productos químicos», «medicamentos, drogas e insumos», «incentivos», «dispositivos» con «solicitado» detrás). SPEC-0009 dejó otro fallo a la vista: la lista de vehículos confundía «extrac**tor**a», «barrera vehicular», «cisterna» de agua y «maquinaria de uso educativo».

## Diseño (sobre casos ya revisados; no mide)
Con las muestras de SPEC-0006, SPEC-0009 y SPEC-0010 como conjunto de diseño:
- `sin_objeto` añade REACTIVO(S), QUIMICO(S), DROGA(S), INCENTIVO(S), SOLICITADO(S), ANUAL, AGRICOLA(S) y los códigos pegados a «USUARIO» («casusuario», «clusuario»).
- `vehiculos` pasa a usar límites de palabra y quita lo que confundía. Ya no basta «vehicular» suelto: hace falta «flota» o «unidad vehicular». «Cisterna» sola deja de contar (el camión cisterna sigue entrando por «camión»). «Maquinaria» pasa a «maquinaria pesada», y «tractor» exige empezar la palabra.
- `max_proveedores` sube de 3 a 6.

### La candidata v5
Archivos en [`docs/candidatas/fraccionamiento-repartido-v5/`](../candidatas/fraccionamiento-repartido-v5/fraccionamiento-repartido.toml).

| | Alertas |
|---|---|
| v3 | 8 040 |
| v5 | **12 836** |
| De la v3 que salen por los temas más estrictos | 157 |
| De la v3 que salen por la lista de vehículos | 40 |
| Nuevas de 4 a 6 proveedores (en la mitad de ajuste) | 4 981 (2 486) |

Las 197 que salen de 2 o 3 proveedores son un subconjunto de lo ya medido, y en el diseño casi todas eran «sin pregunta». Las medidas de SPEC-0006, SPEC-0008 y SPEC-0009 se siguen citando para ese tramo, como aproximación, y se dice así.

## Protocolo, fijado antes de sellar
- **Universo de medida.** Las alertas de la v5 con 4 a 6 proveedores en la mitad de ajuste, **sin las 50 celdas ya vistas en SPEC-0010**.
- **Muestra.** Semilla **`spec0011-v5-1`**, 50 alertas. Sin control.
- **Hoja ciega, cajas y criterio:** los de SPEC-0010.

## Regla de decisión, fijada antes de sellar
La v5 reemplaza a la v3 solo si se cumplen las dos:
- (a) al menos 100 alertas de 4 a 6 proveedores;
- (b) pregunta en pie en al menos 40 de 50, con el extremo inferior del IC95 en al menos el 60 %.

Si no pasan, queda la v3 y el negativo se documenta aquí.

## Criterios de aceptación
- [x] CA-1. Conteo de la v5, como en la tabla.
- [ ] CA-2. Sello en main antes de revisar.
- [ ] CA-3. 50 alertas revisadas a ciegas, con su IC95.
- [ ] CA-4. Veredicto según la regla de arriba.

## Evidencia
Pendiente.
