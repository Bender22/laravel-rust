# Desplegar en Render

El proyecto incluye un `render.yaml` para crear el servicio web a partir del Dockerfile. La imagen compila los recursos frontend y el binario Rust; al arrancar, aplica las migraciones con `migrate --force` y escucha en el puerto `PORT` que Render proporciona.

## Preparación

1. Crea una base de datos PostgreSQL en Render y copia su **Internal Database URL**. Usa la misma región para la base de datos y el servicio web.
2. En Render, crea un Blueprint desde este repositorio y confirma el servicio `laravel-rust-app`.
3. En los ajustes del servicio, define las variables marcadas como manuales:
   - `DATABASE_URL`: la Internal Database URL de PostgreSQL.
   - `APP_KEY`: genera una clave con `laravel key:generate --show` y conserva el valor resultante. No la cambies después del despliegue, porque invalida las sesiones y datos cifrados.
   - `APP_URL`: la URL HTTPS pública del servicio, por ejemplo `https://laravel-rust-app.onrender.com`.
4. Despliega y comprueba que `/up` responda correctamente.

Si usas el flujo OAuth, configura también `OAUTH_REDIRECT_URI` como `${APP_URL}/oauth/callback`, `JWT_ISSUER` con la URL pública y un `JWT_SECRET` persistente y aleatorio. Registra la misma URL de callback en el cliente OAuth.

El servicio del Blueprint está en el plan gratuito de Render, que puede suspenderse cuando no recibe tráfico. PostgreSQL se crea por separado para que elijas el plan y la retención de datos que necesites. La capa de archivos del servicio web es efímera; guarda los datos permanentes en PostgreSQL o en almacenamiento externo.
