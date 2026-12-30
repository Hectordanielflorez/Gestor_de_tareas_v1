ALTER TABLE empresas ADD COLUMN logo_url TEXT;
ALTER TABLE empresas ADD COLUMN portada_url TEXT;
ALTER TABLE empresas ADD COLUMN color_principal TEXT NOT NULL DEFAULT '#176b4d';
ALTER TABLE empresas ADD COLUMN color_secundario TEXT NOT NULL DEFAULT '#e7efe9';
