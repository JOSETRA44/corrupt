# Registros de visitas sintéticos (SPEC-0030)

Personas, empresas y entidades inventadas; los números de documento (40000001…, 50000001…) no son de nadie. `visitas.csv` va en Windows-1252 y separado por punto y coma. `visitas.xlsx` trae dos filas de título y una vacía sobre la cabecera, fechas como números de serie de Excel y una fila sin visitante. Los generó un script de Python con `zipfile`, sin Excel.
