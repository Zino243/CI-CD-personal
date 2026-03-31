# Rust Backend Demo

Backend en Rust con n8n para automatización de CI/CD.

## Arquitectura

```
┌─────────────┐    push     ┌─────────┐         ┌──────────────┐
│   GitHub    │ ──────────▶  │   n8n   │ ──────▶ │  Rust API   │
└─────────────┘   (trigger)  └─────────┘  HTTP   └──────────────┘
                                                      │
                                                      ▼
                                               pnpm test
```

## Componentes

### Rust API (`/`)
Backend que ejecuta tests de un repositorio clonado dinámicamente.

**Funcionalidad:**
1. Clona un repositorio privado de GitHub usando token
2. Ejecuta `pnpm install`
3. Ejecuta `pnpm test`
4. Retorna el resultado via API REST

### n8n (`/n8n`)
Workflow de automatización que escucha eventos de GitHub.

**Funcionalidad:**
1. Detecta push a la rama `dev`
2. Verifica que el commit開始 con `feat (p/main`
3. Envía notificación a Telegram
4. Llama al backend para ejecutar tests
5. Envía resultado por Telegram

## Setup

### 1. Rust Backend

```bash
# Copiar configuración
cp .env.example .env

# Editar .env con tus valores
# GIT_TOKEN=tu_token_github
# REPO_DIR=nombre_del_directorio
# GITHUB_URL=https://github.com/USUARIO/REPO

# Ejecutar
cargo run
```

### 2. n8n

```bash
cd n8n

# Copiar configuración
cp .env.example .env

# Editar .env con tus credenciales
# N8N_BASIC_AUTH_USER=admin
# N8N_BASIC_AUTH_PASSWORD=tu_password

# Iniciar
docker-compose up -d
```

## API

| Endpoint | Método | Descripción |
|----------|--------|-------------|
| `/run_tests` | GET | Ejecuta los tests del repositorio |

**Respuesta exitosa (200):**
```json
{
  "success": true,
  "message": "Tests passed"
}
```

**Respuesta fallida (500):**
```json
{
  "success": false,
  "message": "Tests failed"
}
```

## Variables de Entorno

### Backend (`.env`)
| Variable | Descripción |
|----------|-------------|
| `ADDRESS` | IP del servidor (default: 0.0.0.0) |
| `PORT` | Puerto del servidor (default: 8080) |
| `GIT_TOKEN` | Token de acceso GitHub |
| `REPO_DIR` | Directorio temporal para clonar |
| `GITHUB_URL` | URL del repositorio |
| `DIRECTORY_TEST` | Rama a usar para tests |

### n8n (`.env`)
| Variable | Descripción |
|----------|-------------|
| `N8N_BASIC_AUTH_USER` | Usuario admin |
| `N8N_BASIC_AUTH_PASSWORD` | Password admin |
| `WEBHOOK_URL` | URL pública para webhooks |

## Workflow Import

Los workflows exportados están en `n8n/workflows/`. Para usar:

1. Iniciar n8n
2. Importar JSON desde `Workflows → Import`
3. Configurar credenciales para cada nodo
4. Guardar y activar

## Notas

- No subir `.env` a Git - está en `.gitignore`
- Los workflows en `n8n/workflows/` están exportados sin credenciales
- El directorio clonado se elimina y re-clona en cada ejecución
# CI-CD-personal
