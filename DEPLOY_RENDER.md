# Desplegar en Render con Supabase

El repositorio incluye `render.yaml.old` y un Dockerfile para desplegar Laravel for Rust como servicio web de Render. El contenedor compila los assets de cliente y SSR, inicia el servidor SSR de Node, aplica las migraciones y levanta el servidor Rust en el puerto `PORT`. Render debe proporcionar `APP_KEY` y `DATABASE_URL`; el Blueprint obtiene `APP_URL` de la URL pública que Render asigna. La base de datos vive en Supabase.

## Preparar Supabase

1. Abre tu proyecto Supabase y pulsa **Connect**.
2. Copia el URI de **Session pooler**. Para Render usa el puerto `5432`; la conexión directa puede requerir IPv6.
3. Asegúrate de que tenga `sslmode=require`. Si el URI ya contiene parámetros después de `?`, agrega `&sslmode=require`; de lo contrario, agrega `?sslmode=require`.
4. Si la contraseña contiene caracteres reservados en una URL (`@`, `:`, `/`, `?`, `#`, `&`), codifícalos antes de usar el URI.

El formato es parecido a este. Copia el host y el usuario exactos que muestra Supabase; no los construyas a mano:

```text
postgresql://postgres.<PROJECT_REF>:<PASSWORD>@<POOLER_HOST>:5432/postgres?sslmode=require
```

No publiques ni compartas el URI: incluye la contraseña de la base de datos.

## Usar Supabase en local

Pon el URI Session pooler en `DATABASE_URL` de `.env`; conserva `DB_CONNECTION=postgres` y `APP_URL=http://localhost:8000`. No copies el URI real a `.env.example` ni lo subas a Git.

Comprueba la conexión desde la raíz del proyecto:

```powershell
cargo run -- migrate:status
```

La conexión local actual ya se verificó con este comando. Render ejecuta las migraciones automáticamente al iniciar el servicio.

## Preparar la clave de la aplicación

Desde la raíz, genera una clave y guárdala de forma segura:

```powershell
cargo run -- key:generate --show
```

El comando muestra el valor completo, normalmente con el prefijo `base64:`. En Render pega ese valor completo en **Environment → APP_KEY**; no incluyas `APP_KEY=` ni comillas. `APP_KEY` es una variable de ejecución: no se compila dentro del binario ni se copia desde el `.env` local. Conserva la misma clave en los despliegues futuros: cambiarla invalida sesiones y datos cifrados.

El binario local ahora cambia a la raíz del proyecto con la que se compiló antes de leer `.env`, si encuentra ahí `resources/views/app.html`. Si mueves el binario a otra máquina o ruta, define `APP_BASE_PATH` en el entorno del proceso con la ruta absoluta del proyecto. En PowerShell, desde la raíz del proyecto:

```powershell
$env:APP_BASE_PATH = (Get-Location).Path
& .\target\release\laravel-rust.exe serve --host 127.0.0.1 --port 8000
```

También define `APP_KEY` en el entorno si no se carga desde el `.env` de esa ruta. El contenedor Render fija `APP_BASE_PATH=/app`, donde copia `resources/views/app.html`.

## Crear el Blueprint en Render

Render lee `render.yaml.old` desde el repositorio remoto. Antes de continuar, sube a GitHub, GitLab o Bitbucket los cambios de `render.yaml.old` y del Dockerfile que quieras desplegar.

En el Dashboard de Render:

1. Pulsa **+ New → Blueprint**.
2. Si aún no conectaste tu proveedor Git, conecta GitHub, GitLab o Bitbucket y autoriza el acceso al repositorio.
3. Busca este repositorio y pulsa **Connect**.
4. Elige un nombre para el Blueprint y la rama que contiene los cambios. Deja **Blueprint Path** como `render.yaml.old`.
5. Revisa la vista previa: debe aparecer el servicio web `laravel-rust-app`. El Blueprint crea el servicio web; la base de datos permanece en Supabase.
6. Cuando Render solicite las variables manuales, configura:
   - `DATABASE_URL`: el URI Session pooler de Supabase con `sslmode=require`.
   - `APP_KEY`: el valor que generaste arriba.
7. Pulsa **Deploy Blueprint** (en algunas pantallas aparece como **Apply**) y espera a que el servicio quede Live.

El Blueprint genera y conserva `JWT_SECRET` automáticamente y obtiene `APP_URL` de `RENDER_EXTERNAL_URL`. Si configuras un dominio propio, actualiza `APP_URL` en **Environment** con su URL HTTPS.

Comprueba el despliegue en `https://<tu-servicio>.onrender.com/up`. Si los logs indican que falta `APP_KEY`, abre **Dashboard → servicio → Environment**, crea o actualiza `APP_KEY` con el valor generado arriba y guarda los cambios para que Render reinicie el servicio. El contenedor valida esta variable al arrancar y muestra un error explícito antes de ejecutar migraciones si está vacía.

Si el servicio falla por otra razón, revisa sus logs en Render; el comando de inicio aplica `migrate --force` contra Supabase antes de servir peticiones.

Si usas OAuth, configura también `OAUTH_REDIRECT_URI` como `${APP_URL}/oauth/callback` y `JWT_ISSUER` con la URL pública. Registra la misma callback en tu proveedor OAuth.

El plan gratuito de Render puede suspender el servicio web cuando no recibe tráfico y su disco es efímero. Mantén los datos persistentes en Supabase. Render requiere que el servicio esté conectado a un repositorio remoto y que el Blueprint exista en la rama seleccionada; consulta la [guía oficial de Blueprints](https://render.com/docs/infrastructure-as-code) para más detalles.
