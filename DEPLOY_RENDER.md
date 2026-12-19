# Desplegar en Render con Supabase

El repositorio incluye `render.yaml` y un Dockerfile para desplegar Laravel for Rust como servicio web de Render. El contenedor compila el frontend y el binario Rust; al arrancar, ejecuta las migraciones y escucha en el puerto `PORT`. La base de datos vive en Supabase y se configura con `DATABASE_URL`.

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

Conserva la misma `APP_KEY` en los despliegues futuros: cambiarla invalida sesiones y datos cifrados.

## Crear el Blueprint en Render

Render lee `render.yaml` desde el repositorio remoto. Antes de continuar, sube a GitHub, GitLab o Bitbucket los cambios de `render.yaml` y del Dockerfile que quieras desplegar.

En el Dashboard de Render:

1. Pulsa **+ New → Blueprint**.
2. Si aún no conectaste tu proveedor Git, conecta GitHub, GitLab o Bitbucket y autoriza el acceso al repositorio.
3. Busca este repositorio y pulsa **Connect**.
4. Elige un nombre para el Blueprint y la rama que contiene los cambios. Deja **Blueprint Path** como `render.yaml`.
5. Revisa la vista previa: debe aparecer el servicio web `laravel-rust-app`. El Blueprint crea el servicio web; la base de datos permanece en Supabase.
6. Cuando Render solicite las variables manuales, configura:
   - `DATABASE_URL`: el URI Session pooler de Supabase con `sslmode=require`.
   - `APP_KEY`: el valor que generaste arriba.
   - `APP_URL`: la URL pública HTTPS del servicio, normalmente `https://laravel-rust-app.onrender.com`.
7. Pulsa **Deploy Blueprint** (en algunas pantallas aparece como **Apply**) y espera a que el servicio quede Live.

El Blueprint genera y conserva `JWT_SECRET` automáticamente. Si Render asigna una URL pública distinta, actualiza `APP_URL` en **Environment** con la URL real del servicio.

Comprueba el despliegue en `https://<tu-servicio>.onrender.com/up`. Si el servicio falla al iniciar, revisa sus logs en Render; el comando de inicio aplica `migrate --force` contra Supabase antes de servir peticiones.

Si usas OAuth, configura también `OAUTH_REDIRECT_URI` como `${APP_URL}/oauth/callback` y `JWT_ISSUER` con la URL pública. Registra la misma callback en tu proveedor OAuth.

El plan gratuito de Render puede suspender el servicio web cuando no recibe tráfico y su disco es efímero. Mantén los datos persistentes en Supabase. Render requiere que el servicio esté conectado a un repositorio remoto y que el Blueprint exista en la rama seleccionada; consulta la [guía oficial de Blueprints](https://render.com/docs/infrastructure-as-code) para más detalles.
