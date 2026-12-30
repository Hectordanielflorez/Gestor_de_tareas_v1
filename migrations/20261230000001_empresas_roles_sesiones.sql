CREATE TABLE empresas (
    id INTEGER PRIMARY KEY,
    slug TEXT NOT NULL UNIQUE COLLATE NOCASE
        CHECK (slug = lower(trim(slug)) AND length(slug) BETWEEN 2 AND 80),
    nombre TEXT NOT NULL
        CHECK (length(trim(nombre)) > 0),
    estado TEXT NOT NULL DEFAULT 'activa'
        CHECK (estado IN ('activa', 'suspendida')),
    zona_horaria TEXT NOT NULL DEFAULT 'America/Bogota',
    fecha_creacion TEXT NOT NULL
        DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

CREATE TABLE usuarios (
    id INTEGER PRIMARY KEY,
    empresa_id INTEGER,
    correo TEXT NOT NULL
        COLLATE NOCASE
        CHECK (length(trim(correo)) > 0),
    nombre TEXT NOT NULL
        CHECK (length(trim(nombre)) > 0),
    hash_clave TEXT NOT NULL,
    rol TEXT NOT NULL
        CHECK (rol IN ('superadmin', 'admin', 'lider', 'usuario')),
    estado TEXT NOT NULL DEFAULT 'pendiente'
        CHECK (estado IN ('pendiente', 'activa', 'rechazada', 'suspendida')),
    fecha_creacion TEXT NOT NULL
        DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (empresa_id) REFERENCES empresas(id),
    UNIQUE (id, empresa_id),
    UNIQUE (empresa_id, correo),
    CHECK (
        (rol = 'superadmin' AND empresa_id IS NULL)
        OR
        (rol != 'superadmin' AND empresa_id IS NOT NULL)
    )
);

CREATE TABLE sesiones (
    id TEXT PRIMARY KEY,
    usuario_id INTEGER NOT NULL,
    empresa_id INTEGER,
    hash_token TEXT NOT NULL UNIQUE,
    token_csrf TEXT NOT NULL,
    fecha_creacion TEXT NOT NULL
        DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    fecha_vencimiento TEXT NOT NULL,
    FOREIGN KEY (usuario_id) REFERENCES usuarios(id),
    FOREIGN KEY (usuario_id, empresa_id) REFERENCES usuarios(id, empresa_id)
);

CREATE INDEX indice_sesiones_vencimiento ON sesiones(fecha_vencimiento);

CREATE TABLE intentos_login (
    id INTEGER PRIMARY KEY,
    empresa_id INTEGER,
    correo TEXT NOT NULL COLLATE NOCASE,
    fecha_intento TEXT NOT NULL
        DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now')),
    FOREIGN KEY (empresa_id) REFERENCES empresas(id)
);

