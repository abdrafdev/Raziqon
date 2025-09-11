# Outputs for Raziqon Blockchain Infrastructure

# VPC Outputs
output "vpc_id" {
  description = "ID of the VPC"
  value       = aws_vpc.raziqon.id
}

output "vpc_cidr_block" {
  description = "CIDR block of the VPC"
  value       = aws_vpc.raziqon.cidr_block
}

output "public_subnet_ids" {
  description = "IDs of the public subnets"
  value       = aws_subnet.public[*].id
}

output "private_subnet_ids" {
  description = "IDs of the private subnets"
  value       = aws_subnet.private[*].id
}

output "database_subnet_ids" {
  description = "IDs of the database subnets"
  value       = aws_subnet.database[*].id
}

# EKS Outputs
output "cluster_id" {
  description = "EKS cluster ID"
  value       = aws_eks_cluster.raziqon.id
}

output "cluster_arn" {
  description = "EKS cluster ARN"
  value       = aws_eks_cluster.raziqon.arn
}

output "cluster_endpoint" {
  description = "Endpoint for EKS control plane"
  value       = aws_eks_cluster.raziqon.endpoint
}

output "cluster_security_group_id" {
  description = "Security group ID attached to the EKS cluster"
  value       = aws_eks_cluster.raziqon.vpc_config[0].cluster_security_group_id
}

output "cluster_iam_role_name" {
  description = "IAM role name associated with EKS cluster"
  value       = aws_iam_role.eks_cluster.name
}

output "cluster_iam_role_arn" {
  description = "IAM role ARN associated with EKS cluster"
  value       = aws_iam_role.eks_cluster.arn
}

output "cluster_certificate_authority_data" {
  description = "Base64 encoded certificate data required to communicate with the cluster"
  value       = aws_eks_cluster.raziqon.certificate_authority[0].data
}

output "cluster_primary_security_group_id" {
  description = "The cluster primary security group ID created by the EKS cluster"
  value       = aws_eks_cluster.raziqon.vpc_config[0].cluster_security_group_id
}

output "node_group_arn" {
  description = "Amazon Resource Name (ARN) of the EKS Node Group"
  value       = aws_eks_node_group.raziqon.arn
}

output "node_group_status" {
  description = "Status of the EKS Node Group"
  value       = aws_eks_node_group.raziqon.status
}

# RDS Outputs
output "rds_endpoint" {
  description = "RDS instance endpoint"
  value       = var.enable_rds ? aws_db_instance.raziqon[0].endpoint : null
  sensitive   = true
}

output "rds_port" {
  description = "RDS instance port"
  value       = var.enable_rds ? aws_db_instance.raziqon[0].port : null
}

output "rds_database_name" {
  description = "RDS database name"
  value       = var.enable_rds ? aws_db_instance.raziqon[0].db_name : null
}

output "rds_username" {
  description = "RDS database username"
  value       = var.enable_rds ? aws_db_instance.raziqon[0].username : null
  sensitive   = true
}

# Redis Outputs
output "redis_endpoint" {
  description = "Redis cluster endpoint"
  value       = var.enable_redis ? aws_elasticache_replication_group.raziqon[0].primary_endpoint_address : null
  sensitive   = true
}

output "redis_port" {
  description = "Redis cluster port"
  value       = var.enable_redis ? aws_elasticache_replication_group.raziqon[0].port : null
}

output "redis_auth_token" {
  description = "Redis auth token"
  value       = var.enable_redis ? random_password.redis_auth.result : null
  sensitive   = true
}

# S3 Outputs
output "blockchain_backup_bucket" {
  description = "S3 bucket for blockchain backups"
  value       = aws_s3_bucket.blockchain_backups.id
}

output "blockchain_backup_bucket_arn" {
  description = "S3 bucket ARN for blockchain backups"
  value       = aws_s3_bucket.blockchain_backups.arn
}

output "alb_logs_bucket" {
  description = "S3 bucket for ALB logs"
  value       = aws_s3_bucket.alb_logs.id
}

# Load Balancer Outputs
output "alb_arn" {
  description = "ARN of the Application Load Balancer"
  value       = aws_lb.raziqon.arn
}

output "alb_dns_name" {
  description = "DNS name of the Application Load Balancer"
  value       = aws_lb.raziqon.dns_name
}

output "alb_zone_id" {
  description = "Zone ID of the Application Load Balancer"
  value       = aws_lb.raziqon.zone_id
}

# Route53 Outputs
output "route53_zone_id" {
  description = "Route53 hosted zone ID"
  value       = var.create_route53_zone ? aws_route53_zone.raziqon[0].zone_id : null
}

output "route53_name_servers" {
  description = "Route53 name servers"
  value       = var.create_route53_zone ? aws_route53_zone.raziqon[0].name_servers : null
}

# ACM Certificate Outputs
output "acm_certificate_arn" {
  description = "ARN of the ACM certificate"
  value       = var.create_route53_zone ? aws_acm_certificate.raziqon[0].arn : null
}

output "acm_certificate_status" {
  description = "Status of the ACM certificate"
  value       = var.create_route53_zone ? aws_acm_certificate.raziqon[0].status : null
}

# KMS Key Outputs
output "eks_kms_key_id" {
  description = "KMS key ID used for EKS encryption"
  value       = aws_kms_key.eks.id
}

output "rds_kms_key_id" {
  description = "KMS key ID used for RDS encryption"
  value       = aws_kms_key.rds.id
}

output "s3_kms_key_id" {
  description = "KMS key ID used for S3 encryption"
  value       = aws_kms_key.s3.id
}

output "cloudwatch_kms_key_id" {
  description = "KMS key ID used for CloudWatch encryption"
  value       = aws_kms_key.cloudwatch.id
}

# Security Group Outputs
output "eks_cluster_security_group_id" {
  description = "Security group ID for EKS cluster"
  value       = aws_security_group.eks_cluster.id
}

output "eks_nodes_security_group_id" {
  description = "Security group ID for EKS nodes"
  value       = aws_security_group.eks_nodes.id
}

output "rds_security_group_id" {
  description = "Security group ID for RDS"
  value       = aws_security_group.rds.id
}

output "alb_security_group_id" {
  description = "Security group ID for ALB"
  value       = aws_security_group.alb.id
}

# IAM Role Outputs
output "eks_cluster_role_arn" {
  description = "ARN of the EKS cluster IAM role"
  value       = aws_iam_role.eks_cluster.arn
}

output "eks_node_group_role_arn" {
  description = "ARN of the EKS node group IAM role"
  value       = aws_iam_role.eks_node_group.arn
}

output "aws_load_balancer_controller_role_arn" {
  description = "ARN of the AWS Load Balancer Controller IAM role"
  value       = aws_iam_role.aws_load_balancer_controller.arn
}

output "ebs_csi_driver_role_arn" {
  description = "ARN of the EBS CSI driver IAM role"
  value       = aws_iam_role.ebs_csi_driver.arn
}

# Kubernetes Configuration
output "kubectl_config" {
  description = "kubectl config as generated by the module"
  value = templatefile("${path.module}/templates/kubeconfig.tpl", {
    cluster_name     = aws_eks_cluster.raziqon.name
    endpoint         = aws_eks_cluster.raziqon.endpoint
    region           = var.aws_region
    certificate_data = aws_eks_cluster.raziqon.certificate_authority[0].data
  })
  sensitive = true
}

# Database Connection String
output "database_connection_string" {
  description = "Database connection string"
  value = var.enable_rds ? format(
    "postgresql://%s:%s@%s:%s/%s?sslmode=require",
    aws_db_instance.raziqon[0].username,
    random_password.db_password.result,
    aws_db_instance.raziqon[0].endpoint,
    aws_db_instance.raziqon[0].port,
    aws_db_instance.raziqon[0].db_name
  ) : null
  sensitive = true
}

# Redis Connection String
output "redis_connection_string" {
  description = "Redis connection string"
  value = var.enable_redis ? format(
    "redis://:%s@%s:%s",
    random_password.redis_auth.result,
    aws_elasticache_replication_group.raziqon[0].primary_endpoint_address,
    aws_elasticache_replication_group.raziqon[0].port
  ) : null
  sensitive = true
}

# Monitoring Endpoints
output "prometheus_endpoint" {
  description = "Prometheus endpoint"
  value       = "http://prometheus.raziqon-monitoring.svc.cluster.local:9090"
}

output "grafana_endpoint" {
  description = "Grafana endpoint"
  value       = "http://grafana.raziqon-monitoring.svc.cluster.local:3000"
}

# Application URLs
output "explorer_url" {
  description = "Blockchain explorer URL"
  value       = var.create_route53_zone ? "https://explorer.${var.domain_name}" : "https://${aws_lb.raziqon.dns_name}"
}

output "api_url" {
  description = "Blockchain API URL"
  value       = var.create_route53_zone ? "https://api.${var.domain_name}" : "https://${aws_lb.raziqon.dns_name}/api"
}

output "rpc_url" {
  description = "Blockchain RPC URL"
  value       = var.create_route53_zone ? "https://api.${var.domain_name}/rpc" : "https://${aws_lb.raziqon.dns_name}/rpc"
}

output "websocket_url" {
  description = "Blockchain WebSocket URL"
  value       = var.create_route53_zone ? "wss://api.${var.domain_name}/ws" : "wss://${aws_lb.raziqon.dns_name}/ws"
}

# Environment Configuration
output "environment_config" {
  description = "Environment configuration for applications"
  value = {
    AWS_REGION                = var.aws_region
    EKS_CLUSTER_NAME         = aws_eks_cluster.raziqon.name
    DATABASE_HOST            = var.enable_rds ? aws_db_instance.raziqon[0].endpoint : null
    DATABASE_PORT            = var.enable_rds ? aws_db_instance.raziqon[0].port : null
    DATABASE_NAME            = var.enable_rds ? aws_db_instance.raziqon[0].db_name : null
    DATABASE_USERNAME        = var.enable_rds ? aws_db_instance.raziqon[0].username : null
    REDIS_HOST              = var.enable_redis ? aws_elasticache_replication_group.raziqon[0].primary_endpoint_address : null
    REDIS_PORT              = var.enable_redis ? aws_elasticache_replication_group.raziqon[0].port : null
    S3_BACKUP_BUCKET        = aws_s3_bucket.blockchain_backups.id
    DOMAIN_NAME             = var.domain_name
    ENVIRONMENT             = var.environment
    PROJECT_NAME            = var.project_name
    VPC_ID                  = aws_vpc.raziqon.id
    PRIVATE_SUBNET_IDS      = join(",", aws_subnet.private[*].id)
    PUBLIC_SUBNET_IDS       = join(",", aws_subnet.public[*].id)
  }
  sensitive = true
}

# Helm Values
output "raziqon_helm_values" {
  description = "Helm values for Raziqon deployment"
  value = {
    image = {
      repository = "ghcr.io/raziqon/raziqon-blockchain"
      tag        = "latest"
    }
    service = {
      type = "ClusterIP"
    }
    ingress = {
      enabled   = true
      className = "alb"
      hosts = var.create_route53_zone ? [
        {
          host = "api.${var.domain_name}"
          paths = [
            {
              path     = "/api/v1"
              pathType = "Prefix"
            }
          ]
        }
      ] : []
      tls = var.create_route53_zone ? [
        {
          secretName = "raziqon-api-tls"
          hosts      = ["api.${var.domain_name}"]
        }
      ] : []
    }
    persistence = {
      enabled      = true
      storageClass = "gp3"
      size         = "${var.blockchain_storage_size}Gi"
    }
    resources = {
      requests = {
        cpu    = "1"
        memory = "2Gi"
      }
      limits = {
        cpu    = "4"
        memory = "8Gi"
      }
    }
    nodeSelector = {
      "kubernetes.io/arch" = "amd64"
    }
    tolerations = []
    affinity = {
      podAntiAffinity = {
        preferredDuringSchedulingIgnoredDuringExecution = [
          {
            weight = 100
            podAffinityTerm = {
              labelSelector = {
                matchExpressions = [
                  {
                    key      = "app.kubernetes.io/name"
                    operator = "In"
                    values   = ["raziqon-blockchain"]
                  }
                ]
              }
              topologyKey = "kubernetes.io/hostname"
            }
          }
        ]
      }
    }
  }
}

# Cost Estimation
output "estimated_monthly_cost" {
  description = "Estimated monthly cost (USD) - approximate"
  value = {
    eks_cluster     = 72.00  # $0.10/hour
    node_group      = 438.00 # 3 x c5.xlarge = 3 x $0.192/hour * 730 hours
    rds_instance    = var.enable_rds ? 350.00 : 0    # db.r6g.large
    redis_cluster   = var.enable_redis ? 200.00 : 0  # cache.r6g.large x 2
    nat_gateway     = var.enable_nat_gateway ? 135.00 : 0 # 3 x $45/month
    alb            = 22.50   # $0.0225/hour
    s3_storage     = 50.00   # Estimated
    data_transfer  = 100.00  # Estimated
    total          = var.enable_rds && var.enable_redis && var.enable_nat_gateway ? 1367.50 : 682.50
  }
}

# Backup Information
output "backup_configuration" {
  description = "Backup configuration details"
  value = {
    rds_backup_retention    = var.enable_rds ? var.rds_backup_retention_period : null
    rds_backup_window      = var.enable_rds ? var.rds_backup_window : null
    s3_versioning_enabled  = true
    blockchain_snapshots   = var.enable_blockchain_snapshots
    snapshot_schedule      = var.snapshot_schedule
  }
}

# Security Information
output "security_configuration" {
  description = "Security configuration details"
  value = {
    vpc_flow_logs_enabled    = var.enable_vpc_flow_logs
    cloudtrail_enabled       = var.enable_cloudtrail
    config_enabled           = var.enable_config
    guardduty_enabled        = var.enable_guardduty
    security_hub_enabled     = var.enable_security_hub
    waf_enabled             = var.enable_waf
    shield_advanced_enabled = var.enable_shield_advanced
    encryption_at_rest      = true
    encryption_in_transit   = true
  }
}
