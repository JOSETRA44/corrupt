# SPEC-0034: `ganadores-se-turnan` v2, sobre lo mismo y con poca competencia

Estado: **protocolo fijado; falta contar y sellar** · 2027-01-02 · Sigue a [SPEC-0033](SPEC-0033-ganadores-que-se-turnan.md)

## Problema
La v1 dio 252 alertas y 33 de 50 en pie (IC95 51–79 %). Las que fallaron fueron de dos clases:
- **especialización** (8): cada empresa gana siempre un producto distinto;
- **competencia amplia** (9): el revisor contó como explicación una mediana de cinco postores o más. El criterio no lo decía; la v2 lo fija en la regla.

## Diseño (sobre la muestra de SPEC-0033; no mide)
La v2 está en [`docs/candidatas/ganadores-se-turnan-v2/`](../candidatas/ganadores-se-turnan-v2/). Es la v1 con dos condiciones más:
- **Misma clase de ítem.** Las dos empresas ganan, al menos una vez cada una, un concurso de la misma clase. La clase es la primera palabra de la descripción del ítem, sin «adquisición de», «suministro de», «servicio de» y afines.
- **Poca competencia.** La mediana de postores en sus concursos juntas es de **4 o menos**.

Lo demás no cambia: 5 concursos juntas o más, 2 victorias o más de cada una, y una de las dos gana el 90 % o más.

## Protocolo, fijado antes de contar
- **Universo.** Las alertas de la v2, **sin las 50 de la muestra de SPEC-0033** (`--excluir` con su llave).
- **Muestra.** Semilla **`spec0034-turnos-v2-1`**. Son 50 alertas ordenadas por `md5(semilla || '|' || clave)`; si hay menos, entran todas.
- **Hoja, cajas y criterio.** Los de SPEC-0033, con un cambio: **el número de postores ya no es explicación inocente**, porque la regla ya exige poca competencia. La caja 3 queda para una razón que la hoja muestre de verdad.
- **Medida.** Pregunta en pie (caja 4) sobre n, con su IC95 exacto.

## Regla de decisión, fijada antes de contar
La de SPEC-0006: **nace como experimental** solo si hay (a) al menos 100 alertas y (b) pregunta en pie en al menos el 80 % de la muestra, con el extremo inferior del IC95 en al menos el 60 %. Si nace:
- entra en `reglas/`, con la tabla `buena_pro` cargada por `corrup sync` desde CONOSCE;
- lleva sus pruebas en `crates/infra/tests/reglas.rs`;
- se confirma con el binario real de Linux, alerta por alerta.

Si no nace, el negativo se documenta aquí y no se retoca la regla con esta muestra.

## Criterios de aceptación
- [ ] CA-1. Conteo de la v2, antes de sellar.
- [ ] CA-2. El sello se sube a main antes de revisar.
- [ ] CA-3. La muestra se revisa a ciegas, con su IC95.
- [ ] CA-4. Veredicto, y si nace, regla en el producto confirmada con el binario real.

## Evidencia
Se completa al cerrar.
