# Salarios para Windows

## Crear el paquete

Desde la raíz del proyecto, ejecuta en PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\desktop\Build-Desktop.ps1
```

El paquete queda en `dist\SalariosDesktop` y `dist\SalariosDesktop.zip`. En el ordenador de destino, extrae el ZIP completo y abre `SalariosDesktop.exe`. Hace falta Microsoft Edge, que muestra la aplicación en una ventana propia. El servidor Rust y SQLite se ejecutan localmente; no requieren Render ni conexión a un servidor externo.

## Generar una nueva build

Desde la carpeta raiz del proyecto, ejecuta en PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\desktop\Build-Desktop.ps1
```

El script compila el frontend y el servidor y genera `dist\SalariosDesktop` y `dist\SalariosDesktop.zip`. Cierra la aplicacion antes de reemplazar una version anterior. La base de datos y la configuracion del usuario se conservan en `%LOCALAPPDATA%\SalariosDesktop`.

## Primera cuenta administradora

En la pantalla de inicio de sesión, elige **Crear cuenta**. La primera cuenta de una instalación nueva recibe el rol Administrador. Tú eliges el nombre de usuario y la contraseña; el paquete no incluye credenciales predeterminadas. Las cuentas siguientes no reciben permisos de administrador automáticamente.

## Datos y copias

El runtime, la base de datos y la clave local se guardan en `%LOCALAPPDATA%\SalariosDesktop`. Para hacer una copia, cierra la aplicación y copia esa carpeta completa. La base está en `runtime\storage\app\database.sqlite`. Conserva `desktop-key` para mantener las sesiones existentes.

Si el inicio falla, la aplicación mostrará un mensaje con la ubicación de los registros. Los registros de migración y del servidor están en `runtime\storage\app`.
