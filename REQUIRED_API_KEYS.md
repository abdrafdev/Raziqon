# Required API Keys and Environment Variables

This document lists all required environment variables and API keys for the Raziqon Blockchain production deployment.

## 🔑 **REQUIRED** Environment Variables

These variables are **mandatory** for production deployment:

### Database Configuration
```bash
DATABASE_URL="postgresql://username:password@host:port/database"
DATABASE_HOST="your-rds-endpoint.amazonaws.com"
DATABASE_PORT="5432"
DATABASE_NAME="raziqon"
DATABASE_USERNAME="raziqon"
DATABASE_PASSWORD="your-secure-password"
```

### Redis Configuration
```bash
REDIS_URL="redis://username:password@host:port"
REDIS_HOST="your-elasticache-endpoint.amazonaws.com"
REDIS_PORT="6379"
REDIS_AUTH_TOKEN="your-redis-auth-token"
```

### HashiCorp Vault Configuration
```bash
VAULT_ADDR="https://vault.your-domain.com:8200"
VAULT_ROLE_ID="your-vault-role-id"
VAULT_SECRET_ID="your-vault-secret-id"
VAULT_NAMESPACE="raziqon"  # Optional
VAULT_TOKEN="your-vault-token"  # Alternative to role/secret
```

### AWS Configuration
```bash
AWS_REGION="us-west-2"
AWS_ACCESS_KEY_ID="your-aws-access-key"
AWS_SECRET_ACCESS_KEY="your-aws-secret-key"
AWS_S3_BUCKET="raziqon-blockchain-backups"
AWS_KMS_KEY_ID="arn:aws:kms:region:account:key/key-id"
```

### Kubernetes Configuration
```bash
KUBECONFIG="/path/to/kubeconfig"
KUBE_NAMESPACE="raziqon"
```

## 🔧 **OPTIONAL** Environment Variables

These variables enhance functionality but are not required for basic operation:

### Monitoring & Observability
```bash
# Sentry Error Tracking
SENTRY_DSN="https://your-sentry-dsn@sentry.io/project-id"

# Prometheus Metrics
PROMETHEUS_PUSHGATEWAY_URL="http://pushgateway.monitoring.svc.cluster.local:9091"

# DataDog Integration
DATADOG_API_KEY="your-datadog-api-key"
DATADOG_APP_KEY="your-datadog-app-key"

# New Relic Integration
NEWRELIC_LICENSE_KEY="your-newrelic-license-key"
NEWRELIC_APP_NAME="raziqon-blockchain"
```

### External Blockchain Services
```bash
# Infura (for external blockchain interactions)
INFURA_PROJECT_ID="your-infura-project-id"
INFURA_PROJECT_SECRET="your-infura-secret"

# Alchemy (alternative to Infura)
ALCHEMY_API_KEY="your-alchemy-api-key"

# QuickNode (another alternative)
QUICKNODE_ENDPOINT="https://your-endpoint.quiknode.pro/your-key"
```

### Communication & Notifications
```bash
# Slack Notifications
SLACK_WEBHOOK_URL="https://hooks.slack.com/services/your/webhook/url"
SLACK_BOT_TOKEN="xoxb-your-slack-bot-token"

# Discord Notifications
DISCORD_WEBHOOK_URL="https://discord.com/api/webhooks/your/webhook"

# Telegram Notifications
TELEGRAM_BOT_TOKEN="your-telegram-bot-token"
TELEGRAM_CHAT_ID="your-telegram-chat-id"

# Email Notifications (SendGrid)
SENDGRID_API_KEY="your-sendgrid-api-key"
SENDGRID_FROM_EMAIL="noreply@raziqon.com"

# SMS Notifications (Twilio)
TWILIO_ACCOUNT_SID="your-twilio-account-sid"
TWILIO_AUTH_TOKEN="your-twilio-auth-token"
TWILIO_PHONE_NUMBER="+1234567890"
```

### Incident Management
```bash
# PagerDuty Integration
PAGERDUTY_INTEGRATION_KEY="your-pagerduty-integration-key"
PAGERDUTY_ROUTING_KEY="your-pagerduty-routing-key"
```

### Cloud Storage & CDN
```bash
# Google Cloud Storage
GOOGLE_CLOUD_PROJECT="your-gcp-project-id"
GOOGLE_CLOUD_KEYFILE="/path/to/service-account.json"
GCS_BUCKET="raziqon-blockchain-data"

# DigitalOcean Spaces
DO_SPACES_KEY="your-do-spaces-key"
DO_SPACES_SECRET="your-do-spaces-secret"
DO_SPACES_ENDPOINT="https://your-region.digitaloceanspaces.com"
DO_SPACES_BUCKET="raziqon-backups"

# CloudFront CDN
CLOUDFRONT_DISTRIBUTION_ID="your-cloudfront-distribution-id"
```

### Development & CI/CD
```bash
# Docker Registry
DOCKER_REGISTRY_USERNAME="your-registry-username"
DOCKER_REGISTRY_PASSWORD="your-registry-password"
DOCKER_REGISTRY_URL="ghcr.io"

# GitHub Integration
GITHUB_TOKEN="your-github-personal-access-token"
GITHUB_WEBHOOK_SECRET="your-github-webhook-secret"
```

### Security & Compliance
```bash
# Auth0 Integration
AUTH0_DOMAIN="your-domain.auth0.com"
AUTH0_CLIENT_ID="your-auth0-client-id"
AUTH0_CLIENT_SECRET="your-auth0-client-secret"

# Payment Processing (Stripe)
STRIPE_PUBLISHABLE_KEY="pk_live_your_stripe_publishable_key"
STRIPE_SECRET_KEY="sk_live_your_stripe_secret_key"

# Identity Verification (Jumio)
JUMIO_API_TOKEN="your-jumio-api-token"
JUMIO_API_SECRET="your-jumio-api-secret"
```

### AI & Machine Learning
```bash
# OpenAI Integration (for advanced analytics)
OPENAI_API_KEY="your-openai-api-key"
OPENAI_ORGANIZATION_ID="your-openai-org-id"
```

### Code Analysis & Security
```bash
# CodeQL Analysis
CODEQL_TOKEN="your-codeql-token"

# SonarQube Integration
SONARQUBE_TOKEN="your-sonarqube-token"
SONARQUBE_URL="https://sonarqube.your-domain.com"
```

## 📋 **Environment-Specific Configurations**

### Production Environment
```bash
ENVIRONMENT="production"
LOG_LEVEL="warn"
DEBUG="false"
RUST_LOG="warn"
```

### Staging Environment
```bash
ENVIRONMENT="staging"
LOG_LEVEL="info"
DEBUG="false"
RUST_LOG="info"
```

### Development Environment
```bash
ENVIRONMENT="development"
LOG_LEVEL="debug"
DEBUG="true"
RUST_LOG="debug"
```

## 🔐 **Security Best Practices**

1. **Never commit secrets to version control**
2. **Use HashiCorp Vault or AWS Secrets Manager for secret storage**
3. **Rotate secrets regularly (at least every 90 days)**
4. **Use different secrets for different environments**
5. **Implement least-privilege access policies**
6. **Monitor secret access and usage**
7. **Use encrypted connections for all external services**

## 📝 **Notes**

- **Required variables**: Must be set for the application to start
- **Optional variables**: Enhance functionality but have sensible defaults
- **Environment-specific**: Should be set based on deployment environment
- **Sensitive variables**: Should be stored in secure secret management systems
- **Service-specific**: Only needed if you're using the specific service

## 🚀 **Quick Setup**

1. Copy `env.example` to `.env`
2. Fill in the required variables for your environment
3. Configure optional variables as needed
4. Ensure all secrets are properly secured
5. Test the configuration in a staging environment first

## 📞 **Support**

For questions about specific API keys or configuration:
- Check the service provider's documentation
- Contact the Raziqon development team
- Review the deployment guides in the `deployment/` directory