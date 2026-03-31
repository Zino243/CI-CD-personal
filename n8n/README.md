# n8n Configuration

## Estructura

```
n8n/
├── docker-compose.yml    # Configuración del servicio (ver setup)
├── .env.example          # Variables de entorno necesarias
├── workflows/           # Workflows exportados sin credenciales
│   └── CICDworflow.json
└── README.md
```

## Setup

1. Copiar `.env.example` a `.env`:
   ```bash
   cp n8n/.env.example n8n/.env
   ```

2. Editar `n8n/.env` con tus credenciales:
   ```env
   N8N_BASIC_AUTH_USER=admin
   N8N_BASIC_AUTH_PASSWORD=tu_password_seguro
   WEBHOOK_URL=https://tu-url.ngrok.io
   ```

3. Iniciar n8n:
   ```bash
   cd n8n && docker-compose up -d
   ```

## Importar Workflows

1. Acceder a n8n (http://localhost:5678)
2. Importar workflow desde JSON
3. Configurar credenciales para cada nodo:
   - **GitHub Trigger**: Crear credencial con tu GitHub token
   - **Telegram**: Crear credencial con tu Bot API token
4. Guardar y activar el workflow

## Variables a configurar en el workflow

| Variable | Descripción | Ejemplo |
|----------|-------------|---------|
| `TU_USUARIO` | Tu usuario de GitHub | `tu-usuario` |
| `TU_REPO` | Nombre del repositorio | `mi-proyecto` |
| `TU_CHAT_ID` | Chat ID de Telegram | `123456789` |
| `TU_URL` | URL del backend | `https://tu-dominio.com` |

## Notas

- Los workflows en `workflows/` están exportados **sin credenciales**
- Al importar, n8n preguntará por las credenciales
- No subir archivos de `n8n/data/` a Git
