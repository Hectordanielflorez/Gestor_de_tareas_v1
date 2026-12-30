CREATE TABLE configuracion_sistema (
    clave TEXT PRIMARY KEY
        CHECK (length(trim(clave)) > 0),
    valor TEXT NOT NULL,
    fecha_actualizacion TEXT NOT NULL
        DEFAULT (strftime('%Y-%m-%dT%H:%M:%fZ', 'now'))
);

