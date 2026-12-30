# Modelo de datos

Este modelo describe entidades necesarias para las etapas nuevas. Los nombres
SQL pueden adaptarse a convenciones existentes, pero las relaciones y reglas
de negocio deben mantenerse.

## Multiempresa

Las entidades operativas contienen `empresa_id` y se validan contra el usuario
autenticado. `empresas`, `usuarios` y `sesiones` ya existen en las migraciones
actuales.

## Sedes

### `sedes`

- `id`
- `empresa_id`
- `nombre`
- `codigo`
- `direccion`
- `estado`
- `fecha_creacion`
- `fecha_actualizacion`

Regla: el nombre/codigo se presenta como identificador administrativo de la sede.

## Listas administrables

Las listas siguientes se crean como tablas independientes para permitir
administracion por la empresa y conservar el historial de referencias.

### `tipos_equipo`

- `id`, `empresa_id`, `nombre`, `clase` (`carga`/`lector_radio`), `estado`

### `marcas`

- `id`, `empresa_id`, `nombre`, `estado`

### `duenos`

- `id`, `empresa_id`, `nombre`, `tipo` opcional, `estado`

### `areas`

- `id`, `empresa_id`, `nombre`, `estado`

### `estados_equipo`

- `id`, `empresa_id`, `nombre`, `permite_operacion`, `estado`

Los equipos referencian las filas vigentes o historicas de estas listas. Una
lista no debe borrarse si ya fue usada; se desactiva.

## Equipos

### `equipos`

- `id`
- `empresa_id`
- `clase` (`carga`/`lector_radio`)
- `estado_id`
- `sede_id`
- `area_id`
- `marca_id`
- `tipo_id`
- `dueno_id` (solo carga)
- `numero` (solo carga)
- `codigo_interno` (solo lector/radio)
- `serial`
- `modelo` (solo lector/radio)
- `energia` (solo carga)
- `ultimo_mantenimiento` (solo carga)
- `horometro` (solo carga)
- `observacion`
- `estado_ciclo` (`activo`/`baja`)
- `fecha_baja`
- `motivo_baja`
- `fecha_creacion`
- `fecha_actualizacion`

Reglas:

- El equipo pertenece a una empresa y puede estar asociado a una sede y area.
- `serial` es opcional y no tiene restriccion unica.
- Si el serial falta o se repite entre equipos, se registra una alerta,
  sin impedir el guardado.
- La baja es logica. Conserva inventario, historial, jornadas y tareas.
- Carga requiere `numero`, tipo, marca, energia, dueno, sede, area y estado.
- Lector/radio requiere `codigo_interno`, serial, tipo, marca, modelo, sede,
  area y estado.

### `historial_equipos`

- `id`
- `equipo_id`
- `usuario_id`
- `campo`
- `valor_anterior`
- `valor_nuevo`
- `tipo_cambio`
- `fecha`

Debe registrar cambios administrativos, cambios de jornada, bajas,
reversiones/aprobaciones y carga masiva.

### `alertas_serial`

- `id`
- `empresa_id`
- `equipo_id`
- `serial_normalizado`
- `tipo` (`falta`/`duplicado`)
- `estado` (`abierta`/`resuelta`)
- `fecha_deteccion`
- `fecha_resolucion`

Esta tabla permite recalcular y mostrar alertas sin bloquear el inventario.

### `fotografias_equipo`

- `id`
- `equipo_id`
- `archivo_url`
- `descripcion`
- `usuario_id`
- `fecha_creacion`

Las fotos de una jornada pueden conservarse asociadas a su evidencia.

## Jornadas de verificacion

### `jornadas_verificacion`

- `id`
- `empresa_id`
- `sede_id`
- `usuario_apertura_id`
- `fecha_apertura`
- `fecha_cierre`
- `estado` (`abierta`/`cerrada`)
- `observacion`

Una jornada abierta permite una unica captura activa por equipo y sede.
Al cerrar, todas las entidades de resultado quedan en solo lectura.

### `jornada_equipos`

Instantanea de equipos que debian estar presentes al abrir la jornada.

- `id`
- `jornada_id`
- `equipo_id`
- `estado_inicial`
- `sede_inicial`
- `area_inicial`
- `resultado` (`pendiente`/`verificado`/`con_novedad`/`no_aparece`)
- `usuario_verificacion_id`
- `fecha_verificacion`
- `observacion`
- `foto_url`

La instantanea conserva los datos iniciales incluso si el equipo cambia despues.

### `jornada_equipo_nuevo`

Equipo encontrado que no estaba en inventario.

- `id`
- `jornada_id`
- `clase`
- `datos_temporales_json`
- `usuario_reporte_id`
- `observacion`
- `foto_url`
- `estado_revision` (`pendiente`/`aprobado`/`rechazado`)
- `equipo_creado_id`
- `usuario_revision_id`

La aprobacion convierte los datos temporales en un equipo real.

### `solicitudes_aprobacion`

Cambios sensibles realizados desde una jornada.

- `id`
- `jornada_id`
- `equipo_id`
- `usuario_solicita_id`
- `tipo` (`cambio_serie`/`cambio_sede`/`baja`)
- `valor_anterior_json`
- `valor_nuevo_json`
- `observacion`
- `estado` (`pendiente`/`aprobada`/`rechazada`)
- `usuario_revision_id`
- `fecha_revision`

Solo lider/admin puede aprobar. El cambio no se aplica hasta aprobacion.

## Novedades y tareas

### `novedades`

- `id`
- `empresa_id`
- `jornada_id`
- `jornada_equipo_id`
- `equipo_id`
- `tipo`
- `descripcion`
- `usuario_reporta_id`
- `foto_url`
- `fecha_creacion`
- `estado` (`abierta`/`resuelta`/`cancelada`)

Una novedad puede nacer de `con novedad` o `no aparece`.

### `tareas`

- `id`
- `empresa_id`
- `novedad_id`
- `equipo_id`
- `responsable_id`
- `prioridad` (`baja`/`media`/`alta`/`critica`)
- `fecha_limite`
- `estado` (`abierta`/`en_progreso`/`bloqueada`/`completada`/`cancelada`)
- `descripcion`
- `usuario_creacion_id`
- `fecha_creacion`
- `fecha_actualizacion`

Regla de duplicado:

Se busca una tarea abierta con el mismo `equipo_id`, `novedad.tipo` y
identificador de causa. Si existe, se avisa y no se crea otra tarea. Una
novedad distinta puede crear una tarea distinta.

## Importacion/exportacion Excel

### `importaciones_excel`

- `id`
- `empresa_id`
- `usuario_id`
- `archivo_nombre`
- `hash_archivo`
- `estado` (`previsualizada`/`confirmada`/`rechazada`/`fallida`)
- `cantidad_crear`
- `cantidad_actualizar`
- `cantidad_error`
- `fecha_previsualizacion`
- `fecha_confirmacion`

### `importacion_filas`

- `id`
- `importacion_id`
- `numero_fila`
- `accion` (`crear`/`actualizar`/`error`)
- `datos_json`
- `errores_json`
- `equipo_id`

Ninguna fila se guarda hasta confirmacion administrativa. La confirmacion debe
ser atomica por importacion o por lote claramente identificado.

## Auditoria y eliminacion

No se elimina fisicamente equipo, jornada, novedad, tarea ni evidencia.
Cuando corresponda, se usan estados `baja`, `cerrada`, `cancelada`,
`rechazada` o `resuelta`. Los cambios sensibles deben quedar en
`historial_equipos` o en la entidad de auditoria correspondiente.
