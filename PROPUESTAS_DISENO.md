# Dos propuestas de diseno

Ambas propuestas usan datos inventados y mantienen marca, seguridad y roles
acordados.

## Propuesta A: operacion concentrada

### Jornada de verificacion (celular)

- Encabezado fijo: sede, fecha y avance.
- Barra de busqueda grande por numero, codigo interno, serial o nombre.
- Resultado principal con foto miniatura, identificador, clase y ubicacion.
- Cuatro acciones grandes: Verificado, Con novedad, No aparece y Pendiente.
- Observacion obligatoria aparece como panel inferior cuando se elige novedad
  o no aparece.
- Fotografia desde la camara en la misma pantalla.
- Datos faltantes se muestran en campos compactos y editables.
- Equipo no inventariado: boton secundario visible "Reportar equipo encontrado".
- Boton Finalizar disponible solo al cerrar la jornada.

Ventaja: captura rapida y poco desplazamiento. Riesgo: demasiada informacion
en equipos con muchos datos.

### Inventario (computador)

- Tabla principal con filtros persistentes: sede, area, clase, tipo, estado,
  marca y dueno.
- Busqueda global y vista de alertas de serie.
- Acciones por fila: editar, ver historial y dar de baja.
- Panel lateral con detalle completo y fotografia.
- Exportar Excel y Importar Excel visibles en la barra superior.
- Boton "Nueva jornada" disponible para admin/lider.
- Columna de indicador: activo, baja, serie faltante o serial duplicado.

Ventaja: trabajo administrativo denso y eficiente. Riesgo: requiere disciplina
en filtros y gestion de columnas.

## Propuesta B: flujo guiado por tarjetas

### Jornada de verificacion (celular)

- Paso superior con cuatro estados: Pendientes, Verificados, Novedades y
  No aparecen.
- Tarjetas grandes una a una, sin tabla.
- Cada tarjeta muestra identificador, foto, sede, area y estado.
- Acciones como botones inferiores de pulgar.
- Panel expandible para completar datos y tomar foto.
- Observacion obligatoria dentro del panel.
- Equipo nuevo se reporta con un formulario breve de cuatro pasos.
- Barra de avance y indicador de equipos pendientes siempre visible.

Ventaja: reduce errores al ocultar acciones no necesarias. Riesgo: mas toques
para equipos y usuarios con listas largas.

### Inventario (computador)

- Dashboard superior con indicadores: total, activos, bajas, alertas de serie
  y jornadas abiertas.
- Vista de tarjetas agrupadas por sede, con tabla opcional.
- Filtros desplegables y chips activos.
- Seleccion multiple para exportar o iniciar revision.
- Panel lateral de detalle con pestañas: Datos, Historia, Fotos y Tareas.
- Acciones de baja e importacion separadas para evitar errores.
- Acceso rapido a jornadas recientes y pendientes.

Ventaja: visual, facil de entender y orientado a indicadores. Riesgo: ocupa
mas espacio y puede ser menos denso para operaciones masivas.

## Recomendacion inicial

Usar la estructura de la **Propuesta A** para la jornada celular y la
**Propuesta B** para el inventario de computador:

- La captura movil necesita velocidad y acciones visibles.
- El inventario administrativo necesita contexto, indicadores e historial.
- Ambos deben compartir componentes de ficha de equipo, alertas y evidencias.

Esta recomendacion es un punto de partida. No implica implementar codigo.
