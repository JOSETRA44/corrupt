# 2026-12-30: el SEACE rechazó las descargas de documentos

**Qué pasó.** Durante una comprobación con unas 60 descargas, `prod1.seace.gob.pe` empezó a rechazar al programa. Un intento suelto, más tarde, también fue rechazado. No se sabe cuánto dura.

**Por qué.** Lo más probable es el ritmo: un script lanzó hasta cuatro procesos `corrup documento` a la vez. La pausa de 0,7 s entre pedidos y el cortacircuito viven **en cada proceso**, así que ninguno supo de los demás ni se detuvo cuando otro fue rechazado.

**Qué se hizo.** Se dejó de pedir. No se cambió de identidad ni de dirección. El análisis siguió con las copias locales.

**Qué lo evita ahora.** `scripts/validar.py` va de uno en uno, se detiene al primer rechazo y tiene `--solo-local`. Desde DT-001 (2026-12-31), la pausa por sitio se comparte entre los procesos del equipo. Desde DT-017 también se comparte el cortacircuito, y desde DT-018 un rechazo pausa el sitio 6 horas para todos los procesos. Lo que pasó aquí ya no se repetiría: al primer rechazo, los cuatro procesos habrían dejado de pedir.

**Para quien siga.** Prueba primero **un** documento. Si lo rechaza, espera; mientras tanto, el usuario puede abrirlo en su navegador y registrarlo con `corrup documento <URL> --archivo <RUTA>`.
