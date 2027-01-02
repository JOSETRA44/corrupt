# SPEC-0032: visitas cuya institución se llama como una empresa que contrata con el Estado

Estado: **en curso** · 2027-01-02 · Cierra el CA-V2 de [SPEC-0027](SPEC-0027-comites-directas-y-tres-pistas.md) y sigue a [SPEC-0030](SPEC-0030-registro-de-visitas.md)

## Problema
Con SPEC-0030, `corrup` ya lee el registro de visitas que la persona baja. Pero una visita sola no responde nada. La pregunta de la pista de SPEC-0027 es si quien visitó es una empresa que le vende al Estado, y si por esas fechas le vendió.

## Qué hace
`corrup visitantes` lista cada visita cuya **institución** se llama como una **empresa** (RUC 20) que aparece como proveedor en las órdenes, las ofertas, las compras directas o las adjudicaciones. Por visita da:
- la empresa con ese nombre y **todos** los RUC que lo comparten (`rucs_con_ese_nombre`);
- el funcionario, el cargo, la entidad y el motivo;
- cuántas órdenes tuvo la empresa en los **90 días** antes y después de la visita;
- un aviso: solo se parecen los nombres, y eso no prueba que sea la misma empresa (Constitución III.2).

Es de solo lectura. No crea alertas ni entra en `corrup analizar`.

**Cómo se comparan los nombres**, fijado antes de ver datos reales (aquí no hay ninguno):
- Se pasan a mayúsculas, sin tildes ni signos, y se quita la forma societaria del final (SAC, SA, EIRL, SRL, SCRL, SAA o su forma larga).
- Un nombre que queda con menos de 5 letras no se cruza, ni tampoco «particular», «ninguna», «independiente», «persona natural», «no registra» u «otros».
- Solo RUC 20: las personas naturales con negocio (RUC 10) no se cruzan. Sus nombres son de personas, y cruzar personas por nombre sería un dato personal más (Constitución III.1) con más homónimos.

## Lo que no hace
- No decide si la visita influyó. Una visita antes de una compra es una coincidencia en el tiempo.
- No busca nombres parecidos, solo iguales tras normalizar: una errata en el registro deja fuera la visita.
- No mide nada. Sin un registro real, no hay con qué medir cuántas coincidencias son la misma empresa. La primera vez que la persona cargue uno, conviene revisar a mano las coincidencias antes de usarlas.

## Criterios de aceptación
- [ ] CA-1. Con datos inventados, la prueba de `corrup visitantes` comprueba cinco cosas:
  - cruza «Empresa Inventada SAC» con los dos RUC que comparten ese nombre;
  - cuenta solo las órdenes de los 90 días;
  - no cruza «PARTICULAR» ni «persona natural», ni una institución vacía;
  - no cruza un RUC 10;
  - cada fila lleva el aviso.
- [ ] CA-2. CI en verde y el binario real de Linux da lo mismo con el registro sintético de SPEC-0030.
- [ ] CA-3. `docs/fuentes.md` y `estado.md` al día.

## Evidencia
Se completa al cerrar.
