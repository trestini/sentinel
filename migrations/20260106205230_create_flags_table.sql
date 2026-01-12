-- Add migration script here

-- Habilita a extensão de UUID se ainda não estiver habilitada
CREATE EXTENSION IF NOT EXISTS "uuid-ossp";

CREATE TABLE flags (
    id UUID PRIMARY KEY DEFAULT uuid_generate_v4(),
    key VARCHAR(255) NOT NULL UNIQUE,
    name VARCHAR(255) NOT NULL,
    description TEXT,
    is_enabled BOOLEAN NOT NULL DEFAULT FALSE,
    -- O tipo JSONB é crucial para flexibilidade em arquiteturas modernas
    rules JSONB NOT NULL DEFAULT '[]'::jsonb, 
    created_at TIMESTAMPTZ NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMPTZ NOT NULL DEFAULT NOW()
);

-- Index para busca rápida por chave (feature flag lookup é 99% leitura por chave)
CREATE INDEX idx_flags_key ON flags(key);
