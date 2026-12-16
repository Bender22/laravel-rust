# Salarios para Windows

## Crear el paquete

Desde la raíz del proyecto, ejecuta en PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\desktop\Build-Desktop.ps1
```

El paquete queda en `dist\SalariosDesktop`. Se puede comprimir esa carpeta y extraerla en el ordenador de destino. Hace falta Windows con Microsoft Edge instalado; Edge muestra la aplicación en una ventana propia. El servidor Rust y SQLite se ejecutan localmente y no requieren Render ni una cuenta en un servidor.

## Iniciar

Abre `SalariosDesktop.exe` desde el paquete. Inicia el servidor y abre la ventana de la aplicación sin mostrar una terminal. Si necesitas diagnosticar un problema, puedes iniciar `Start-Salarios.vbs` o ejecutar el script desde PowerShell:

```powershell
powershell -ExecutionPolicy Bypass -File .\Start-Salarios.ps1
```

La primera ejecución puede tardar un poco mientras prepara la base de datos. El usuario y sus datos se guardan en la base SQLite del equipo. No se sincronizan con otras computadoras.

## Datos y copias

La aplicación mantiene su runtime, base de datos y clave local en `%LOCALAPPDATA%\SalariosDesktop`. Para hacer una copia, cierra la ventana y copia esa carpeta completa. La base está en `runtime\storage\app\database.sqlite`. No borres `desktop-key`: la aplicación la usa para firmar sesiones existentes.

La ventana se abre en una dirección local de loopback y el servidor se detiene al cerrar la ventana. Si el arranque falla, revisa `runtime\storage\app\desktop-server.log` y `desktop-server-error.log`.
