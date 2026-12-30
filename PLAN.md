# Plan del producto

## Principios

- El inventario de equipos es el centro del sistema.
- Las tareas nacen de novedades encontradas en jornadas de verificacion.
- Los datos iniciales y los ejemplos de este plan son inventados.
- Se conserva la etapa 1 ya realizada.
- No se elimina fisicamente un equipo: pasa a estado de baja.

## Etapas

1. **Base tecnica (hecha)**
   - Proyecto Rust.
   - Conexion SQLite.
   - Ejecucion de migraciones.
   - Configuracion inicial.

2. **Empresas, roles, login y sesiones**
   - Empresas y usuarios.
   - Roles superadmin, admin, lider y usuario.
   - Login, sesiones, CSRF y control de intentos.
   - Alcance de datos por empresa.
   - Login y invitaciones mantienen el comportamiento acordado.

3. **Sedes, listas y equipos**
   - Sedes.
   - Listas administrables de tipos, marcas, duenos, areas y estados.
   - Equipos de carga y lectores/radios.
   - Crear, editar, buscar, filtrar y consultar historial.
   - Serie opcional y repetible, con alerta visible.
   - Baja logica con conservacion del historial.

4. **Importar y exportar Excel**
   - Importacion `.xlsx` con vista previa.
   - Preview separado en crear, actualizar y errores.
   - Confirmacion administrativa obligatoria antes de guardar.
   - Exportacion del inventario y del resultado de jornadas.

5. **Jornada de verificacion desde el celular**
   - Apertura por admin/lider para una sede.
   - Instantanea de los equipos que debian estar en la sede.
   - Busqueda de equipo y estados verificado, con novedad y no aparece.
   - Completar datos faltantes y adjuntar una foto.
   - Observacion obligatoria para con novedad y no aparece.
   - Reporte de equipo encontrado fuera del inventario.
   - Avance por estado y pendientes.
   - Cambio de serie, sede o baja sujeto a aprobacion.
   - Cierre en solo lectura.

6. **Novedades y tareas**
   - Una novedad crea una tarea vinculada al equipo.
   - Responsable, prioridad, fecha limite y estado.
   - Deteccion de tarea abierta duplicada por equipo y novedad.
   - Aviso y rechazo de duplicado.

7. **Invitaciones, marca de la empresa e indicadores**
   - Invitaciones y enlaces de acceso.
   - Marca visual por empresa.
   - Indicadores de inventario, jornadas y tareas.

## Fuera de alcance por ahora

- Codigo QR por equipo.
- Checklist diario.
- Mantenimientos programados.

Estos elementos se consideran despues de cerrar las etapas 1 a 7.

## Criterios transversales

- Multiempresa: toda informacion operativa pertenece a una empresa.
- Auditoria: cambios relevantes conservan usuario, fecha y valor anterior.
- Permisos:
  - superadmin: alcance global.
  - admin: administracion de su empresa.
  - lider: operacion y aprobacion dentro de su alcance.
  - usuario: consulta y captura asignada.
- Estados e interfaces deben mostrar alertas y errores sin guardar datos parciales.
- Ningun borrado fisico de equipos, jornadas, novedades o tareas.
