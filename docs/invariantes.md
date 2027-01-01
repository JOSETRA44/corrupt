# Invariantes

Reglas que se cumplen siempre. Las que tienen prueba se vigilan solas con `cargo test`; `crates/cli/tests/documentacion.rs` comprueba que cada prueba citada exista.

| Id | Regla | Vigilada por |
|---|---|---|
| INV-01 | Un bloqueo o captcha detiene el acceso a ese sitio, en todos los procesos del equipo; no se reintenta ni se prueba otra URL | `no_insiste_ante_un_bloqueo`, `distingue_un_captcha_de_un_pdf`, `un_rechazo_pausa_el_sitio_y_un_404_no`, `tras_un_rechazo_no_se_pide_otra_url_del_sitio`, `un_rechazo_pausa_el_sitio_para_todo_el_equipo` |
| INV-02 | Tras varios fallos seguidos se deja descansar al sitio, y varios procesos respetan juntos la pausa y el cortacircuito | `el_cortacircuito_abre_y_se_repone`, `respeta_retry_after_razonable`, `dos_procesos_comparten_el_ritmo`, `dos_procesos_comparten_el_cortacircuito` |
| INV-03 | Toda regla trae explicaciones inocentes y formula una pregunta | `la_constitucion_exige_explicaciones_y_pregunta` |
| INV-04 | Toda regla corre sin datos; una sin su fuente dice «no disponible», y cada regla declara todas las fuentes que lee y solo esas exige | `todas_las_reglas_corren_sobre_datos_vacios`, `sin_su_fuente_una_regla_no_esta_disponible`, `fraccionamiento_corre_sin_oece`, `toda_regla_declara_las_fuentes_que_lee`, `toda_regla_declara_al_menos_una_fuente` |
| INV-05 | Volver a analizar no duplica alertas | `reevaluar_no_duplica` |
| INV-06 | Lo cargado coincide con la huella oficial; si no, se conserva lo anterior | `carga_reemplaza_y_verifica` |
| INV-07 | Un formato desconocido es un error, no cero filas | `un_formato_desconocido_es_un_error` |
| INV-08 | Lo que no cambió no se descarga | `un_mes_caido_no_detiene_y_lo_que_no_cambio_no_se_baja`, `una_fuente_cerrada_no_se_vuelve_a_bajar` |
| INV-09 | Todo documento declara lo que no se pudo leer | `lee_pdf_dentro_de_zip_y_declara_lo_omitido` |
| INV-10 | El informe es neutral y declara lo que falta | `el_informe_es_neutral_y_declara_lo_que_falta` |
| INV-11 | Una solicitud no inventa datos personales | `la_solicitud_no_inventa_datos_personales` |
| INV-12 | Toda herramienta MCP se declara de solo lectura | `toda_herramienta_se_explica_y_es_de_solo_lectura` |
| INV-13 | Un RUC se valida con su dígito verificador | `rechaza_digito_errado_longitud_y_codigos_de_consorcio` |
| INV-14 | Los enlaces, pruebas y reglas que cita la documentación existen | `los_enlaces_llevan_a_un_archivo`, `las_pruebas_citadas_existen`, `el_readme_nombra_todas_las_reglas` |
| INV-20 | El SQL del agente no escribe, no lee archivos ni el entorno, no adjunta bases, no carga extensiones ni cambia su configuración | `el_sql_del_agente_no_escribe_ni_lee_archivos` (31 intentos por la vía real; solo pasa un SELECT), `la_conexion_de_lectura_rechaza_escribir_leer_archivos_y_extensiones` (sentencias crudas), `sin_las_protecciones_los_ataques_si_funcionan` (control) |
| INV-15 | Mismos datos, mismo `id`: el orden de las filas no cambia ninguna alerta, y dos alertas no comparten `id` | `el_id_distingue_alertas_del_mismo_par_y_fecha`, `el_id_no_depende_del_orden_de_los_datos` |
| INV-16 | Ninguna alerta se muestra en la consola sin sus explicaciones inocentes y su madurez | `toda_alerta_se_ve_con_sus_explicaciones` |
| INV-17 | Filtrar por departamento no esconde alertas de órdenes | `filtrar_por_departamento_no_esconde_las_alertas_de_ordenes` |
| INV-18 | Una base de una versión anterior se abre para leer sin perder nada, y el programa avisa si sus alertas son de otra versión de las reglas | `una_base_de_una_version_anterior_se_puede_leer`, `avisa_si_las_alertas_son_de_otra_version` |
| INV-19 | Lo que la persona anota no toca la base y volver a analizar no lo borra | `la_ultima_revision_manda_y_una_linea_rota_no_se_calla`, `una_revision_se_guarda_y_se_ve_en_la_lista` |

## Sin prueba automática
Se comprueban a mano; convertirlas en prueba es deuda.

| Id | Regla | Cómo comprobarla |
|---|---|---|
| INV-21 | Las dependencias apuntan hacia adentro | `cargo tree -p corrup-dominio` no muestra ningún otro crate `corrup-*` |
| INV-22 | Ninguna regla nombra a una entidad, empresa, persona o partido | Leer `reglas/` |
| INV-23 | Ningún commit acredita a un agente de IA | `git log --format=%B` sin líneas `Co-Authored-By` |
