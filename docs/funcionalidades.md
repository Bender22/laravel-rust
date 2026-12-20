# Funcionalidades de Focus

Focus es un espacio personal con herramientas para organizar tareas, llevar el seguimiento de jornadas e ingresos y consultar combinaciones de Loto. El acceso a las secciones depende de los permisos del rol; las cuentas administradoras tienen acceso completo.

## Inicio

Presenta el espacio personal y ofrece accesos a otras funciones. Su implementación está en `resources/js/pages/Home.vue`.

## Todo

Lista tareas personales. Permite crear tareas con descripción, marcarlas como completadas, filtrarlas por estado y eliminarlas. La página está en `resources/js/pages/Tasks/Index.vue`; sus datos pertenecen al usuario autenticado.

## Loto

Permite guardar combinaciones de seis números, revisar las combinaciones guardadas y buscar coincidencias con una selección de números. Los permisos del rol pueden controlar el acceso, la creación y la eliminación. La página está en `resources/js/pages/Loto/Index.vue`.

## Salarios

Es un planificador salarial basado en jornadas trabajadas y tarifas configurables. Registra horas o tramos de entrada y salida, identifica jornadas festivas y calcula una estimación bruta según las tarifas. Incluye resúmenes mensuales y anuales. La página está en `resources/js/pages/SalaryPlanner/Index.vue`.

## Finanzas

Registra ingresos y gastos reales con fecha, categoría, importe y concepto opcional. Presenta balances mensuales y anuales y agrupa los gastos del mes por categoría. Sus movimientos son privados de cada usuario. La página está en `resources/js/pages/Money/Index.vue` y sus operaciones están en `src/http/handlers/money.rs`.

## Cuentas

Solo está disponible para administradores. Permite crear cuentas, asignar roles, restablecer contraseñas y eliminar cuentas que no sean administradoras ni la cuenta activa. Al borrarla se eliminan también los datos dependientes. Desde la misma sección se pueden crear roles, editar permisos y eliminar roles personalizados que no estén asignados a ninguna cuenta. Los roles del sistema Administrador y Acceso completo están protegidos. El perfil inicial Inicio y Loto se elimina mediante migración cuando ya no está asignado; si alguna cuenta aún lo usa, primero hay que reasignarla. La página está en `resources/js/pages/Admin/Users.vue`.

## Menú de usuario y Ajustes

El menú del nombre de usuario ofrece el cambio de tema, el modo claro/oscuro y el cambio de contraseña. El enlace Ajustes aparece allí para los roles autorizados y permite seleccionar el motor de base de datos que se usará en el siguiente inicio. La página está en `resources/js/pages/Settings/Index.vue`.

## Navegación y permisos

La barra principal se define en `resources/js/components/AppNavigation.vue`. Muestra Inicio, Todo, Loto, Salarios, Finanzas y Cuentas de acuerdo con los permisos compartidos por `HandleInertiaRequests`. Ajustes aparece en el menú de usuario. Las rutas también aplican middleware de permisos en `src/routes/web.rs`; ocultar un enlace no sustituye la autorización del servidor.
