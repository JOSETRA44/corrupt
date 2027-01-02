-- Sin índices ni claves: cada mes se reemplaza completo dentro de una transacción.
CREATE TABLE IF NOT EXISTS archivo_fuente (nombre VARCHAR, url VARCHAR, sha256 VARCHAR, obtenido TIMESTAMP, filas BIGINT);
-- postores_oece es numberOfTenderers: NO es el número de ofertas (OBS-0001, DT-002). Las ofertas están en la tabla oferta.
CREATE TABLE IF NOT EXISTS proceso (
  mes VARCHAR, ocid VARCHAR, titulo VARCHAR, descripcion VARCHAR, metodo VARCHAR, categoria VARCHAR,
  entidad_id VARCHAR, entidad VARCHAR, entidad_ruc VARCHAR, departamento VARCHAR,
  monto_pen DOUBLE, publicado DATE, postores_oece INTEGER, inscritos INTEGER);
CREATE TABLE IF NOT EXISTS item (
  mes VARCHAR, ocid VARCHAR, descripcion VARCHAR, cubso VARCHAR, unspsc VARCHAR,
  cantidad DOUBLE, unidad VARCHAR, monto DOUBLE, moneda VARCHAR, estado VARCHAR);
-- Empresas que el OECE identifica. NO equivale a «quienes ofertaron»: ver docs/observaciones/OBS-0001.
CREATE TABLE IF NOT EXISTS postor (mes VARCHAR, ocid VARCHAR, proveedor_id VARCHAR, proveedor VARCHAR);
-- Quién ofertó, por convocatoria e ítem (SPEC-0001). Un consorcio viene con su código del SEACE, no con un RUC.
CREATE TABLE IF NOT EXISTS oferta (anio INTEGER, convocatoria VARCHAR, item VARCHAR, proveedor_id VARCHAR, proveedor VARCHAR, presentada DATE);
-- SPEC-0026: integrantes de cada consorcio, del archivo «Consorcios adjudicados». Trae a los ganadores, no a todos los que ofertaron.
CREATE TABLE IF NOT EXISTS consorcio (anio INTEGER, consorcio_id VARCHAR, consorcio VARCHAR, integrante_id VARCHAR, integrante VARCHAR);
-- SPEC-0027: quién evaluó cada convocatoria. Son funcionarios en su cargo, pero sin documento de identidad: dos personas
-- con el mismo nombre se confunden, y un vínculo nunca se da por cierto por el nombre (Constitución III.2).
CREATE TABLE IF NOT EXISTS comite (anio INTEGER, convocatoria VARCHAR, integrante VARCHAR);
-- SPEC-0034: buena pro por ítem de CONOSCE (ADJUDICACIONES), con el valor referencial. entidad_id lleva el RUC de la entidad.
CREATE TABLE IF NOT EXISTS buena_pro (anio INTEGER, convocatoria VARCHAR, item VARCHAR, entidad_id VARCHAR, entidad VARCHAR, objeto VARCHAR,
  tipo VARCHAR, descripcion_item VARCHAR, estado VARCHAR, referencial DOUBLE, adjudicado DOUBLE, proveedor_id VARCHAR, proveedor VARCHAR,
  convocada DATE, fecha DATE);
-- SPEC-0030: el registro de visitas, de un archivo que bajó la persona. Sin números de documento.
CREATE TABLE IF NOT EXISTS visita (archivo VARCHAR, fila INTEGER, fecha DATE, hora VARCHAR, visitante VARCHAR, institucion VARCHAR,
  funcionario VARCHAR, cargo VARCHAR, entidad VARCHAR, motivo VARCHAR);
-- SPEC-0027: compras sin concurso, con la causa legal que se invocó (el OECE no la trae). Empieza un año antes que el resto.
CREATE TABLE IF NOT EXISTS directa (anio INTEGER, convocatoria VARCHAR, item VARCHAR, entidad_id VARCHAR, entidad VARCHAR, causa VARCHAR,
  proceso VARCHAR, descripcion VARCHAR, proveedor_id VARCHAR, proveedor VARCHAR, monto_pen DOUBLE, convocada DATE, buena_pro DATE);
-- fin_registrado NO mide el atraso: varias entidades lo mueven solo para registrar la liquidación (SPEC-0027).
CREATE TABLE IF NOT EXISTS contrato_seace (anio INTEGER, convocatoria VARCHAR, contrato_id VARCHAR, numero VARCHAR, proveedor_id VARCHAR,
  monto DOUBLE, moneda VARCHAR, firmado DATE, inicio DATE, fin_previsto DATE, fin_registrado DATE, con_resolucion VARCHAR);
CREATE TABLE IF NOT EXISTS adjudicacion (
  mes VARCHAR, ocid VARCHAR, adjudicacion_id VARCHAR, proveedor_id VARCHAR, proveedor VARCHAR,
  monto DOUBLE, moneda VARCHAR, fecha DATE);
CREATE TABLE IF NOT EXISTS contrato (
  mes VARCHAR, ocid VARCHAR, contrato_id VARCHAR, adjudicacion_id VARCHAR, titulo VARCHAR,
  monto DOUBLE, moneda VARCHAR, monto_final DOUBLE, firmado DATE, inicio DATE, fin DATE);
CREATE TABLE IF NOT EXISTS documento (
  mes VARCHAR, ocid VARCHAR, contrato_id VARCHAR, tipo VARCHAR, titulo VARCHAR, url VARCHAR,
  formato VARCHAR, publicado DATE);
CREATE TABLE IF NOT EXISTS orden (
  mes VARCHAR, entidad_ruc VARCHAR, entidad VARCHAR, departamento VARCHAR, numero VARCHAR, descripcion VARCHAR,
  objeto VARCHAR, estado VARCHAR, tipo VARCHAR, monto DOUBLE, moneda VARCHAR,
  proveedor_ruc VARCHAR, proveedor VARCHAR, emision DATE);
CREATE TABLE IF NOT EXISTS sancion (ruc VARCHAR, proveedor VARCHAR, inicio DATE, fin DATE, resolucion VARCHAR, motivo VARCHAR);
-- persona_id es un seudónimo del documento de identidad (Constitución III.1).
CREATE TABLE IF NOT EXISTS socio (ruc VARCHAR, persona_id VARCHAR, nombre VARCHAR, rol VARCHAR, desde DATE);
-- DT-009: cada fila distinta que alguna vez publicó la lista, y entre qué cargas estuvo publicada. visto_hasta es la
-- primera carga en que ya no estaba (NULL: sigue). Solo crece con lo que cambia entre cargas.
-- DT-008: lo que una carga notó y no bloqueó (por ejemplo, columnas nuevas). Se ve en `corrup estado`.
CREATE TABLE IF NOT EXISTS aviso_fuente (nombre VARCHAR, cuando TIMESTAMP, aviso VARCHAR);
CREATE TABLE IF NOT EXISTS sancion_historia (ruc VARCHAR, proveedor VARCHAR, inicio DATE, fin DATE, resolucion VARCHAR,
  motivo VARCHAR, visto_desde TIMESTAMP, visto_hasta TIMESTAMP);
CREATE TABLE IF NOT EXISTS socio_historia (ruc VARCHAR, persona_id VARCHAR, nombre VARCHAR, rol VARCHAR, desde DATE,
  visto_desde TIMESTAMP, visto_hasta TIMESTAMP);
-- DT-010 (Constitución I.3): al recargar un mes del OECE, cada fila que salió («baja») o entró («alta») en cualquiera
-- de sus seis tablas, como JSON, con la fecha y las huellas de la versión anterior y la nueva. La versión anterior es la
-- vigente sin las altas y con las bajas. Lo que no cambió no se guarda dos veces.
CREATE TABLE IF NOT EXISTS version_oece (mes VARCHAR, tabla VARCHAR, cambio VARCHAR, fila VARCHAR, cuando TIMESTAMP,
  huella_anterior VARCHAR, huella VARCHAR);
-- SPEC-0019: con qué versión se evaluó cada regla por última vez. Sin esto, «0 alertas» y «nunca se evaluó» se confunden.
CREATE TABLE IF NOT EXISTS evaluacion (regla VARCHAR, version INTEGER, alertas BIGINT, cuando TIMESTAMP);
CREATE TABLE IF NOT EXISTS alerta (
  id VARCHAR, regla VARCHAR, version INTEGER, peso INTEGER, ocid VARCHAR, entidad_id VARCHAR, entidad VARCHAR,
  sujeto_id VARCHAR, sujeto VARCHAR, valor DOUBLE, referencia DOUBLE, detalle VARCHAR, monto DOUBLE,
  fecha DATE, evaluada TIMESTAMP);
