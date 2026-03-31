# Rust Backend Demo

Backend en Rust (Axum) para ejecutar tests de un repositorio clonado dinámicamente.

## Funcionalidad

1. Clona un repositorio privado de GitHub usando token de acceso
2. Ejecuta `pnpm install` para instalar dependencias
3. Ejecuta `pnpm test` para correr los tests
4. Retorna el resultado via API REST

## Setup

1. Copiar `.env.example` a `.env`:
   ```bash
   cp .env.example .env
   ```

2. Configurar variables en `.env`:
   ```env
   ADDRESS=0.0.0.0
   PORT=8080
   
   GIT_TOKEN=tu_token_github
   REPO_DIR=nombre_del_directorio
   GITHUB_URL=https://github.com/USUARIO/REPO
   
   DIRECTORY_TEST=dev
   ```

3. Instalar dependencias y correr:
   ```bash
   cargo run
   ```

## API

| Endpoint | Método | Descripción |
|----------|--------|-------------|
| `/run_tests` | GET | Ejecuta los tests del repositorio |

### Respuesta exitosa (200)
```json
{
  "success": true,
  "message": "Tests passed"
}
```

### Respuesta fallida (500)
```json
{
  "success": false,
  "message": "Tests failed"
}
```

## Notas

- El directorio del repositorio clonado se elimina y re-clona en cada ejecución
- El token GitHub se usa para acceder a repositorios privados (formato: `https://TOKEN@github.com/...`)
- No subir `.env` a Git - está en `.gitignore`
