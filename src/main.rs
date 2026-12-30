use std::{env, error::Error, net::SocketAddr, path::Path, str::FromStr};

use argon2::{
    password_hash::{PasswordHash, PasswordHasher, PasswordVerifier, SaltString},
    Argon2,
};
use axum::{
    extract::{Path as Ruta, State},
    http::{header, HeaderMap, HeaderValue, StatusCode},
    response::{Html, IntoResponse, Redirect, Response},
    routing::{get, post},
    Form, Json, Router,
};
use chrono::{Duration, Utc};
use rand::rngs::OsRng;
use serde::Deserialize;
use serde_json::json;
use sha2::{Digest, Sha256};
use sqlx::{
    sqlite::{SqliteConnectOptions, SqlitePoolOptions},
    Row, SqlitePool,
};
use tracing_subscriber::{fmt, prelude::*, EnvFilter};
use uuid::Uuid;

const MIGRATIONS_PATH: &str = "migrations";
const COOKIE_SESION: &str = "sesion";
const COOKIE_CSRF: &str = "csrf_login";
const DURACION_SESION_HORAS: i64 = 8;

#[derive(Clone)]
struct EstadoAplicacion {
    base_datos: SqlitePool,
}

#[derive(Debug)]
struct Configuracion {
    direccion_base_datos: String,
    puerto: u16,
}

impl Configuracion {
    fn desde_entorno() -> Result<Self, Box<dyn Error>> {
        dotenvy::dotenv().ok();
        Ok(Self {
            direccion_base_datos: env::var("DATABASE_URL")
                .unwrap_or_else(|_| "sqlite://datos/gestor.db?mode=rwc".to_owned()),
            puerto: env::var("PORT")
                .unwrap_or_else(|_| "3000".to_owned())
                .parse()?,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
enum Rol {
    Superadmin,
    Admin,
    Lider,
    Usuario,
}

impl Rol {
    fn desde_texto(valor: &str) -> Option<Self> {
        match valor {
            "superadmin" => Some(Self::Superadmin),
            "admin" => Some(Self::Admin),
            "lider" => Some(Self::Lider),
            "usuario" => Some(Self::Usuario),
            _ => None,
        }
    }
}

#[derive(Debug, Clone)]
struct SesionActual {
    empresa_id: Option<i64>,
    rol: Rol,
}

#[derive(Deserialize)]
struct LoginFormulario {
    correo: String,
    clave: String,
    csrf: String,
}

#[derive(Deserialize)]
struct CrearEmpresaFormulario {
    slug: String,
    nombre: String,
}

async fn crear_pool(direccion: &str) -> Result<SqlitePool, Box<dyn Error>> {
    preparar_directorio_base_datos(direccion)?;
    let opciones = SqliteConnectOptions::from_str(direccion)?
        .create_if_missing(true)
        .foreign_keys(true);
    let pool = SqlitePoolOptions::new()
        .max_connections(5)
        .connect_with(opciones)
        .await?;
    sqlx::migrate::Migrator::new(Path::new(MIGRATIONS_PATH))
        .await?
        .run(&pool)
        .await?;
    Ok(pool)
}

fn preparar_directorio_base_datos(direccion: &str) -> Result<(), Box<dyn Error>> {
    let ruta = direccion
        .split_once('?')
        .map_or(direccion, |(ruta, _)| ruta)
        .strip_prefix("sqlite://");
    let Some(ruta) = ruta else {
        return Ok(());
    };
    if ruta.is_empty() || ruta == ":memory:" {
        return Ok(());
    }
    let ruta = Path::new(ruta);
    if let Some(directorio) = ruta
        .parent()
        .filter(|directorio| !directorio.as_os_str().is_empty())
    {
        std::fs::create_dir_all(directorio)?;
    }
    Ok(())
}

fn hash_texto(texto: &str) -> String {
    hex::encode(Sha256::digest(texto.as_bytes()))
}

fn hash_clave(clave: &str) -> Result<String, argon2::password_hash::Error> {
    let sal = SaltString::generate(&mut OsRng);
    Ok(Argon2::default()
        .hash_password(clave.as_bytes(), &sal)?
        .to_string())
}

fn verificar_clave(clave: &str, hash: &str) -> bool {
    PasswordHash::new(hash).ok().is_some_and(|hash| {
        Argon2::default()
            .verify_password(clave.as_bytes(), &hash)
            .is_ok()
    })
}

fn token_aleatorio() -> String {
    Uuid::new_v4().simple().to_string() + &Uuid::new_v4().simple().to_string()
}

fn cookie_valor<'a>(cabeceras: &'a HeaderMap, nombre: &str) -> Option<&'a str> {
    let cookies = cabeceras.get(header::COOKIE)?.to_str().ok()?;
    cookies.split(';').find_map(|parte| {
        let (clave, valor) = parte.trim().split_once('=')?;
        (clave == nombre).then_some(valor)
    })
}

fn crear_cookie(nombre: &str, valor: &str, duracion_horas: i64) -> String {
    format!(
        "{nombre}={valor}; Max-Age={}; Path=/; HttpOnly; Secure; SameSite=Lax",
        duracion_horas * 60 * 60
    )
}

async fn obtener_sesion(base_datos: &SqlitePool, cabeceras: &HeaderMap) -> Option<SesionActual> {
    let token = cookie_valor(cabeceras, COOKIE_SESION)?;
    let hash_token = hash_texto(token);
    let fila = sqlx::query(
        "SELECT s.usuario_id, s.empresa_id, u.rol
         FROM sesiones s
         JOIN usuarios u ON u.id = s.usuario_id
         WHERE s.hash_token = ? AND s.fecha_vencimiento > ?",
    )
    .bind(hash_token)
    .bind(Utc::now().format("%Y-%m-%dT%H:%M:%fZ").to_string())
    .fetch_optional(base_datos)
    .await
    .ok()??;

    Some(SesionActual {
        empresa_id: fila.get("empresa_id"),
        rol: Rol::desde_texto(&fila.get::<String, _>("rol"))?,
    })
}

fn requerir_superadmin(sesion: Option<SesionActual>) -> Result<SesionActual, StatusCode> {
    let sesion = sesion.ok_or(StatusCode::UNAUTHORIZED)?;
    (sesion.rol == Rol::Superadmin && sesion.empresa_id.is_none())
        .then_some(sesion)
        .ok_or(StatusCode::FORBIDDEN)
}

async fn pagina_inicio() -> Html<&'static str> {
    Html(
        r#"<!doctype html><html lang="es-CO"><head><meta charset="utf-8">
<meta name="viewport" content="width=device-width,initial-scale=1">
<title>Gestor de tareas</title></head><body>
<main><h1>Gestor de tareas empresarial</h1>
<p>Servidor disponible. Esta pantalla provisional será reemplazada por el inicio de sesión de la empresa.</p></main>
</body></html>"#,
    )
}

async fn health(State(estado): State<EstadoAplicacion>) -> impl IntoResponse {
    match sqlx::query("SELECT 1").execute(&estado.base_datos).await {
        Ok(_) => (
            StatusCode::OK,
            Json(json!({"estado": "ok", "base_datos": "ok"})),
        )
            .into_response(),
        Err(error) => {
            tracing::error!(%error, "La base de datos no responde");
            (
                StatusCode::SERVICE_UNAVAILABLE,
                Json(json!({"estado": "error", "base_datos": "no_responde"})),
            )
                .into_response()
        }
    }
}

async fn login_empresa(
    State(estado): State<EstadoAplicacion>,
    Ruta(slug): Ruta<String>,
    cabeceras: HeaderMap,
    Form(formulario): Form<LoginFormulario>,
) -> Response {
    let empresa = match sqlx::query("SELECT id, estado FROM empresas WHERE lower(slug) = lower(?)")
        .bind(&slug)
        .fetch_optional(&estado.base_datos)
        .await
    {
        Ok(Some(empresa)) => empresa,
        Ok(None) => return StatusCode::NOT_FOUND.into_response(),
        Err(_) => return StatusCode::INTERNAL_SERVER_ERROR.into_response(),
    };
    if empresa.get::<String, _>("estado") != "activa" {
        return StatusCode::FORBIDDEN.into_response();
    }

    let empresa_id = empresa.get::<i64, _>("id");
    let csrf_cookie = cookie_valor(&cabeceras, COOKIE_CSRF);
    if csrf_cookie != Some(formulario.csrf.as_str()) {
        return StatusCode::FORBIDDEN.into_response();
    }

    let intentos = sqlx::query(
        "SELECT COUNT(*) AS cantidad FROM intentos_login
         WHERE empresa_id = ? AND lower(correo) = lower(?)
         AND fecha_intento > ?",
    )
    .bind(empresa_id)
    .bind(&formulario.correo)
    .bind(
        (Utc::now() - Duration::minutes(10))
            .format("%Y-%m-%dT%H:%M:%fZ")
            .to_string(),
    )
    .fetch_one(&estado.base_datos)
    .await;
    if intentos
        .ok()
        .is_some_and(|fila| fila.get::<i64, _>("cantidad") >= 5)
    {
        return StatusCode::TOO_MANY_REQUESTS.into_response();
    }

    let usuario = sqlx::query(
        "SELECT id, hash_clave, estado FROM usuarios
         WHERE empresa_id = ? AND lower(correo) = lower(?)",
    )
    .bind(empresa_id)
    .bind(&formulario.correo)
    .fetch_optional(&estado.base_datos)
    .await;
    let usuario_id = match usuario {
        Ok(Some(usuario)) if usuario.get::<String, _>("estado") == "activa" => {
            let hash = usuario.get::<String, _>("hash_clave");
            verificar_clave(&formulario.clave, &hash).then(|| usuario.get::<i64, _>("id"))
        }
        _ => None,
    };
    let Some(usuario_id) = usuario_id else {
        let _ = sqlx::query("INSERT INTO intentos_login (empresa_id, correo) VALUES (?, ?)")
            .bind(empresa_id)
            .bind(&formulario.correo)
            .execute(&estado.base_datos)
            .await;
        return StatusCode::UNAUTHORIZED.into_response();
    };

    let token_sesion = token_aleatorio();
    let token_csrf = token_aleatorio();
    let vencimiento = Utc::now() + Duration::hours(DURACION_SESION_HORAS);
    if sqlx::query(
        "INSERT INTO sesiones
         (id, usuario_id, empresa_id, hash_token, token_csrf, fecha_vencimiento)
         VALUES (?, ?, ?, ?, ?, ?)",
    )
    .bind(Uuid::new_v4().to_string())
    .bind(usuario_id)
    .bind(empresa_id)
    .bind(hash_texto(&token_sesion))
    .bind(hash_texto(&token_csrf))
    .bind(vencimiento.format("%Y-%m-%dT%H:%M:%fZ").to_string())
    .execute(&estado.base_datos)
    .await
    .is_err()
    {
        return StatusCode::INTERNAL_SERVER_ERROR.into_response();
    }

    let mut respuesta = Redirect::to(&format!("/e/{slug}/mi-turno")).into_response();
    respuesta.headers_mut().append(
        header::SET_COOKIE,
        HeaderValue::from_str(&crear_cookie(
            COOKIE_SESION,
            &token_sesion,
            DURACION_SESION_HORAS,
        ))
        .expect("La cookie debe tener caracteres válidos"),
    );
    respuesta
}

async fn salir(State(estado): State<EstadoAplicacion>, cabeceras: HeaderMap) -> impl IntoResponse {
    if let Some(token) = cookie_valor(&cabeceras, COOKIE_SESION) {
        let _ = sqlx::query("DELETE FROM sesiones WHERE hash_token = ?")
            .bind(hash_texto(token))
            .execute(&estado.base_datos)
            .await;
    }
    let mut respuesta = Redirect::to("/").into_response();
    respuesta.headers_mut().append(
        header::SET_COOKIE,
        HeaderValue::from_static("sesion=; Max-Age=0; Path=/; HttpOnly; Secure; SameSite=Lax"),
    );
    respuesta
}

async fn listar_empresas(State(estado): State<EstadoAplicacion>, cabeceras: HeaderMap) -> Response {
    let sesion = match requerir_superadmin(obtener_sesion(&estado.base_datos, &cabeceras).await) {
        Ok(sesion) => sesion,
        Err(codigo) => return codigo.into_response(),
    };
    let _ = sesion;
    match sqlx::query("SELECT id, slug, nombre, estado, zona_horaria FROM empresas ORDER BY id")
        .fetch_all(&estado.base_datos)
        .await
    {
        Ok(filas) => Json(
            filas
                .into_iter()
                .map(|fila| {
                    json!({
                        "id": fila.get::<i64, _>("id"),
                        "slug": fila.get::<String, _>("slug"),
                        "nombre": fila.get::<String, _>("nombre"),
                        "estado": fila.get::<String, _>("estado"),
                        "zona_horaria": fila.get::<String, _>("zona_horaria")
                    })
                })
                .collect::<Vec<_>>(),
        )
        .into_response(),
        Err(error) => {
            tracing::error!(%error, "No se pudieron listar las empresas");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

async fn crear_empresa(
    State(estado): State<EstadoAplicacion>,
    cabeceras: HeaderMap,
    Json(formulario): Json<CrearEmpresaFormulario>,
) -> Response {
    if requerir_superadmin(obtener_sesion(&estado.base_datos, &cabeceras).await).is_err() {
        return StatusCode::FORBIDDEN.into_response();
    }
    let slug = formulario.slug.trim().to_lowercase();
    let nombre = formulario.nombre.trim();
    if slug.len() < 2 || nombre.is_empty() {
        return StatusCode::BAD_REQUEST.into_response();
    }
    match sqlx::query("INSERT INTO empresas (slug, nombre) VALUES (?, ?)")
        .bind(slug)
        .bind(nombre)
        .execute(&estado.base_datos)
        .await
    {
        Ok(resultado) => (
            StatusCode::CREATED,
            Json(json!({"id": resultado.last_insert_rowid()})),
        )
            .into_response(),
        Err(sqlx::Error::Database(error)) if error.is_unique_violation() => (
            StatusCode::CONFLICT,
            Json(json!({"error": "slug_existente"})),
        )
            .into_response(),
        Err(error) => {
            tracing::error!(%error, "No se pudo crear la empresa");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

async fn suspender_empresa(
    State(estado): State<EstadoAplicacion>,
    cabeceras: HeaderMap,
    Ruta(empresa_id): Ruta<i64>,
) -> Response {
    if requerir_superadmin(obtener_sesion(&estado.base_datos, &cabeceras).await).is_err() {
        return StatusCode::FORBIDDEN.into_response();
    }
    match sqlx::query("UPDATE empresas SET estado = 'suspendida' WHERE id = ?")
        .bind(empresa_id)
        .execute(&estado.base_datos)
        .await
    {
        Ok(resultado) if resultado.rows_affected() == 1 => StatusCode::NO_CONTENT.into_response(),
        Ok(_) => StatusCode::NOT_FOUND.into_response(),
        Err(error) => {
            tracing::error!(%error, "No se pudo suspender la empresa");
            StatusCode::INTERNAL_SERVER_ERROR.into_response()
        }
    }
}

fn crear_router(base_datos: SqlitePool) -> Router {
    Router::new()
        .route("/", get(pagina_inicio))
        .route("/health", get(health))
        .route("/e/{empresa}/login", post(login_empresa))
        .route("/salir", post(salir))
        .route(
            "/superadmin/empresas",
            get(listar_empresas).post(crear_empresa),
        )
        .route(
            "/superadmin/empresas/{id}/suspender",
            post(suspender_empresa),
        )
        .with_state(EstadoAplicacion { base_datos })
}

async fn crear_superadmin() -> Result<(), Box<dyn Error>> {
    let configuracion = Configuracion::desde_entorno()?;
    let base_datos = crear_pool(&configuracion.direccion_base_datos).await?;
    print!("Correo del superadmin: ");
    std::io::Write::flush(&mut std::io::stdout())?;
    let mut correo = String::new();
    std::io::stdin().read_line(&mut correo)?;
    print!("Nombre del superadmin: ");
    std::io::Write::flush(&mut std::io::stdout())?;
    let mut nombre = String::new();
    std::io::stdin().read_line(&mut nombre)?;
    let clave = rpassword::prompt_password("Contraseña: ")?;
    let confirmacion = rpassword::prompt_password("Confirma la contraseña: ")?;
    if clave.is_empty() || clave != confirmacion {
        return Err("La contraseña no coincide o está vacía".into());
    }
    sqlx::query(
        "INSERT INTO usuarios
         (correo, nombre, hash_clave, rol, estado)
         VALUES (?, ?, ?, 'superadmin', 'activa')",
    )
    .bind(correo.trim())
    .bind(nombre.trim())
    .bind(hash_clave(&clave).map_err(|error| std::io::Error::other(error.to_string()))?)
    .execute(&base_datos)
    .await?;
    println!("Superadmin creado.");
    Ok(())
}

#[tokio::main]
async fn main() -> Result<(), Box<dyn Error>> {
    if env::args().nth(1).as_deref() == Some("crear-superadmin") {
        return crear_superadmin().await;
    }
    tracing_subscriber::registry()
        .with(EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info")))
        .with(fmt::layer())
        .init();
    let configuracion = Configuracion::desde_entorno()?;
    let base_datos = crear_pool(&configuracion.direccion_base_datos).await?;
    let app = crear_router(base_datos);
    let direccion = SocketAddr::from(([0, 0, 0, 0], configuracion.puerto));
    let listener = tokio::net::TcpListener::bind(direccion).await?;
    tracing::info!(%direccion, "Servidor iniciado");
    axum::serve(listener, app).await?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use std::{
        path::PathBuf,
        time::{SystemTime, UNIX_EPOCH},
    };

    use axum::{
        body::Body,
        http::{header, Request, StatusCode},
    };
    use sqlx::{
        sqlite::{SqliteConnectOptions, SqlitePoolOptions},
        Row,
    };
    use tower::ServiceExt;

    use super::{crear_router, hash_clave, hash_texto, verificar_clave, MIGRATIONS_PATH};

    fn ruta_temporal() -> PathBuf {
        let marcador = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .expect("El reloj debe estar después de la época Unix")
            .as_nanos();
        std::env::temp_dir().join(format!(
            "gestor_tareas_etapa2_{}_{}.db",
            std::process::id(),
            marcador
        ))
    }

    async fn base_datos_temporal() -> sqlx::SqlitePool {
        let ruta = ruta_temporal();
        let opciones = SqliteConnectOptions::new()
            .filename(&ruta)
            .create_if_missing(true)
            .foreign_keys(true);
        let pool = SqlitePoolOptions::new()
            .max_connections(1)
            .connect_with(opciones)
            .await
            .expect("Debe crear la base temporal");
        sqlx::migrate::Migrator::new(std::path::Path::new(MIGRATIONS_PATH))
            .await
            .expect("Debe cargar las migraciones")
            .run(&pool)
            .await
            .expect("Debe ejecutar las migraciones");
        pool
    }

    async fn crear_sesion(
        pool: &sqlx::SqlitePool,
        usuario_id: i64,
        empresa_id: Option<i64>,
        token: &str,
    ) {
        sqlx::query(
            "INSERT INTO sesiones
             (id, usuario_id, empresa_id, hash_token, token_csrf, fecha_vencimiento)
             VALUES (?, ?, ?, ?, ?, '2099-12-31T00:00:00.000Z')",
        )
        .bind(uuid::Uuid::new_v4().to_string())
        .bind(usuario_id)
        .bind(empresa_id)
        .bind(hash_texto(token))
        .bind(hash_texto("csrf"))
        .execute(pool)
        .await
        .expect("Debe crear la sesión");
    }

    #[tokio::test]
    async fn migraciones_activan_llaves_foraneas_y_aplican_checks() {
        let pool = base_datos_temporal().await;
        let llaves = sqlx::query("PRAGMA foreign_keys")
            .fetch_one(&pool)
            .await
            .expect("Debe consultar llaves foraneas");
        assert_eq!(llaves.get::<i64, _>("foreign_keys"), 1);

        let resultado = sqlx::query(
            "INSERT INTO usuarios
             (correo, nombre, hash_clave, rol, estado)
             VALUES ('super@ejemplo.test', 'Super', 'hash', 'superadmin', 'activa')",
        )
        .execute(&pool)
        .await;
        assert!(resultado.is_ok());

        let resultado = sqlx::query(
            "INSERT INTO usuarios
             (correo, nombre, hash_clave, rol, estado)
             VALUES ('super2@ejemplo.test', 'Super 2', 'hash', 'superadmin', 'activa')",
        )
        .execute(&pool)
        .await;
        assert!(resultado.is_ok());
    }

    #[tokio::test]
    async fn superadmin_lista_empresas_pero_admin_recibe_sin_permiso() {
        let pool = base_datos_temporal().await;
        let empresa_id = sqlx::query("INSERT INTO empresas (slug, nombre) VALUES ('uno', 'Uno')")
            .execute(&pool)
            .await
            .expect("Debe crear empresa")
            .last_insert_rowid();
        let superadmin_id = sqlx::query(
            "INSERT INTO usuarios
             (correo, nombre, hash_clave, rol, estado)
             VALUES ('super@ejemplo.test', 'Super', 'hash', 'superadmin', 'activa')",
        )
        .execute(&pool)
        .await
        .expect("Debe crear superadmin")
        .last_insert_rowid();
        let admin_id = sqlx::query(
            "INSERT INTO usuarios
             (empresa_id, correo, nombre, hash_clave, rol, estado)
             VALUES (?, 'admin@uno.test', 'Admin', 'hash', 'admin', 'activa')",
        )
        .bind(empresa_id)
        .execute(&pool)
        .await
        .expect("Debe crear admin")
        .last_insert_rowid();
        crear_sesion(&pool, superadmin_id, None, "token-super").await;
        crear_sesion(&pool, admin_id, Some(empresa_id), "token-admin").await;

        let respuesta_superadmin = crear_router(pool.clone())
            .oneshot(
                Request::builder()
                    .uri("/superadmin/empresas")
                    .header(header::COOKIE, "sesion=token-super")
                    .body(Body::empty())
                    .expect("Debe construir solicitud"),
            )
            .await
            .expect("Debe obtener respuesta");
        assert_eq!(respuesta_superadmin.status(), StatusCode::OK);

        let respuesta_admin = crear_router(pool)
            .oneshot(
                Request::builder()
                    .uri("/superadmin/empresas")
                    .header(header::COOKIE, "sesion=token-admin")
                    .body(Body::empty())
                    .expect("Debe construir solicitud"),
            )
            .await
            .expect("Debe obtener respuesta");
        assert_eq!(respuesta_admin.status(), StatusCode::FORBIDDEN);
    }

    #[tokio::test]
    async fn login_rechaza_usuario_de_otra_empresa() {
        let pool = base_datos_temporal().await;
        let empresa_uno = sqlx::query("INSERT INTO empresas (slug, nombre) VALUES ('uno', 'Uno')")
            .execute(&pool)
            .await
            .expect("Debe crear empresa uno")
            .last_insert_rowid();
        let empresa_dos = sqlx::query("INSERT INTO empresas (slug, nombre) VALUES ('dos', 'Dos')")
            .execute(&pool)
            .await
            .expect("Debe crear empresa dos")
            .last_insert_rowid();
        let hash = hash_clave("ClaveSegura123").expect("Debe crear hash");
        sqlx::query(
            "INSERT INTO usuarios
             (empresa_id, correo, nombre, hash_clave, rol, estado)
             VALUES (?, 'persona@dos.test', 'Persona', ?, 'usuario', 'activa')",
        )
        .bind(empresa_dos)
        .bind(hash)
        .execute(&pool)
        .await
        .expect("Debe crear usuario");

        let respuesta = crear_router(pool)
            .oneshot(
                Request::builder()
                    .method("POST")
                    .uri("/e/uno/login")
                    .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
                    .header(header::COOKIE, "csrf_login=csrf-prueba")
                    .body(Body::from(
                        "correo=persona%40dos.test&clave=ClaveSegura123&csrf=csrf-prueba",
                    ))
                    .expect("Debe construir solicitud"),
            )
            .await
            .expect("Debe obtener respuesta");
        assert_eq!(respuesta.status(), StatusCode::UNAUTHORIZED);
        assert_ne!(empresa_uno, empresa_dos);
    }

    #[tokio::test]
    async fn contrasena_se_verifica_con_argon2id() {
        let hash = hash_clave("ClaveSegura123").expect("Debe crear hash");
        assert!(hash.starts_with("$argon2id$"));
        assert!(verificar_clave("ClaveSegura123", &hash));
        assert!(!verificar_clave("ClaveIncorrecta", &hash));
    }
}
