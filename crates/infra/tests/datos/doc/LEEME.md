# Documentos de Word 97-2003 para las pruebas (DT-006)

Copias sin cambios de archivos de prueba de [Apache POI](https://github.com/apache/poi/tree/trunk/test-data/document), bajo la [Licencia Apache 2.0](https://www.apache.org/licenses/LICENSE-2.0). Apache POI: Copyright The Apache Software Foundation. This product includes software developed by The Apache Software Foundation (https://www.apache.org/).

| Archivo | Original en POI | Para qué |
|---|---|---|
| `SampleDoc.doc` | `SampleDoc.doc` | Dos páginas, texto de un byte (cp1252) |
| `Bug47286.doc` | `Bug47286.doc` | Texto en UTF-16 (cirílico) |
| `innertable.doc` | `innertable.doc` | Tablas anidadas |
| `hyperlink.doc` | `hyperlink.doc` | Un campo: solo queda su resultado |
| `password_tika_binaryrc4.doc` | `password_tika_binaryrc4.doc` | Cifrado (RC4): se declara |
| `Word6.doc` | `Word6.doc` | Word 6: formato no admitido, se declara |
| `clusterfuzz-5832867957309440.doc` | `clusterfuzz-testcase-minimized-POIHWPFFuzzer-5832867957309440.doc` | Contenedor dañado, hallado por fuzzing: se declara sin caerse |

No contienen datos de compras ni de personas.
