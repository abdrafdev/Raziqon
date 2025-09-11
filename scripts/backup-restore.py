#!/usr/bin/env python3
"""
Backup and Restore System for Raziqon Blockchain
Handles PostgreSQL database backups, blockchain data backups, and S3 integration
"""

import os
import sys
import json
import subprocess
import argparse
import logging
import boto3
import gzip
import shutil
from datetime import datetime, timezone
from pathlib import Path
from typing import Dict, List, Optional, Any
import psutil
import hashlib

# Configure logging
logging.basicConfig(
    level=logging.INFO,
    format='%(asctime)s - %(levelname)s - %(message)s',
    handlers=[
        logging.FileHandler('backup-restore.log'),
        logging.StreamHandler(sys.stdout)
    ]
)
logger = logging.getLogger(__name__)

class BackupRestoreManager:
    """Comprehensive backup and restore system"""
    
    def __init__(self, config: Dict[str, Any]):
        self.config = config
        self.db_config = config.get('database', {})
        self.s3_config = config.get('s3', {})
        self.backup_config = config.get('backup', {})
        
        # Initialize S3 client if configured
        self.s3_client = None
        if self.s3_config.get('enabled', False):
            self.s3_client = boto3.client(
                's3',
                aws_access_key_id=self.s3_config.get('access_key_id'),
                aws_secret_access_key=self.s3_config.get('secret_access_key'),
                region_name=self.s3_config.get('region', 'us-west-2')
            )
        
        # Backup paths
        self.local_backup_dir = Path(self.backup_config.get('local_dir', '/opt/raziqon/backups'))
        self.local_backup_dir.mkdir(parents=True, exist_ok=True)
        
        # Database connection parameters
        self.db_host = self.db_config.get('host', 'localhost')
        self.db_port = self.db_config.get('port', 5432)
        self.db_name = self.db_config.get('database', 'raziqon')
        self.db_user = self.db_config.get('username', 'raziqon')
        self.db_password = self.db_config.get('password', '')
        
        # Blockchain data paths
        self.blockchain_data_dir = Path(config.get('blockchain_data_dir', '/opt/raziqon/data'))
        
    def create_database_backup(self, backup_name: Optional[str] = None) -> str:
        """Create PostgreSQL database backup"""
        timestamp = datetime.now(timezone.utc).strftime('%Y%m%d_%H%M%S')
        
        if backup_name is None:
            backup_name = f"raziqon_db_backup_{timestamp}"
        else:
            backup_name = f"{backup_name}_{timestamp}"
        
        backup_file = self.local_backup_dir / f"{backup_name}.sql"
        compressed_file = self.local_backup_dir / f"{backup_name}.sql.gz"
        
        logger.info(f"Creating database backup: {backup_file}")
        
        try:
            # Set environment variables for pg_dump
            env = os.environ.copy()
            if self.db_password:
                env['PGPASSWORD'] = self.db_password
            
            # Run pg_dump
            cmd = [
                'pg_dump',
                '--host', str(self.db_host),
                '--port', str(self.db_port),
                '--username', self.db_user,
                '--dbname', self.db_name,
                '--verbose',
                '--clean',
                '--if-exists',
                '--create',
                '--format=plain',
                '--file', str(backup_file)
            ]
            
            result = subprocess.run(cmd, env=env, capture_output=True, text=True)
            
            if result.returncode != 0:
                raise Exception(f"pg_dump failed: {result.stderr}")
            
            # Compress the backup
            with open(backup_file, 'rb') as f_in:
                with gzip.open(compressed_file, 'wb') as f_out:
                    shutil.copyfileobj(f_in, f_out)
            
            # Remove uncompressed file
            backup_file.unlink()
            
            # Calculate checksum
            checksum = self._calculate_file_checksum(compressed_file)
            
            # Create metadata file
            metadata = {
                'backup_type': 'database',
                'backup_name': backup_name,
                'timestamp': timestamp,
                'file_path': str(compressed_file),
                'file_size': compressed_file.stat().st_size,
                'checksum': checksum,
                'database_info': {
                    'host': self.db_host,
                    'port': self.db_port,
                    'database': self.db_name,
                    'username': self.db_user
                }
            }
            
            metadata_file = compressed_file.with_suffix('.sql.gz.meta')
            with open(metadata_file, 'w') as f:
                json.dump(metadata, f, indent=2)
            
            logger.info(f"Database backup created successfully: {compressed_file}")
            logger.info(f"Backup size: {self._format_bytes(compressed_file.stat().st_size)}")
            
            # Upload to S3 if configured
            if self.s3_client:
                self._upload_to_s3(compressed_file, f"database/{backup_name}.sql.gz")
                self._upload_to_s3(metadata_file, f"database/{backup_name}.sql.gz.meta")
            
            return str(compressed_file)
            
        except Exception as e:
            logger.error(f"Database backup failed: {e}")
            raise
    
    def restore_database_backup(self, backup_file: str, target_db: Optional[str] = None) -> bool:
        """Restore PostgreSQL database from backup"""
        backup_path = Path(backup_file)
        
        if not backup_path.exists():
            # Try to download from S3
            if self.s3_client:
                s3_key = f"database/{backup_path.name}"
                try:
                    self.s3_client.download_file(
                        self.s3_config['bucket'],
                        s3_key,
                        str(backup_path)
                    )
                    logger.info(f"Downloaded backup from S3: {s3_key}")
                except Exception as e:
                    logger.error(f"Failed to download backup from S3: {e}")
                    return False
            else:
                logger.error(f"Backup file not found: {backup_file}")
                return False
        
        logger.info(f"Restoring database from backup: {backup_path}")
        
        try:
            # Verify checksum if metadata exists
            metadata_file = backup_path.with_suffix(backup_path.suffix + '.meta')
            if metadata_file.exists():
                with open(metadata_file, 'r') as f:
                    metadata = json.load(f)
                
                expected_checksum = metadata.get('checksum')
                if expected_checksum:
                    actual_checksum = self._calculate_file_checksum(backup_path)
                    if actual_checksum != expected_checksum:
                        raise Exception("Backup file checksum verification failed")
                    logger.info("Backup file checksum verified")
            
            # Decompress if needed
            if backup_path.suffix == '.gz':
                decompressed_file = backup_path.with_suffix('')
                with gzip.open(backup_path, 'rb') as f_in:
                    with open(decompressed_file, 'wb') as f_out:
                        shutil.copyfileobj(f_in, f_out)
                restore_file = decompressed_file
            else:
                restore_file = backup_path
            
            # Set environment variables
            env = os.environ.copy()
            if self.db_password:
                env['PGPASSWORD'] = self.db_password
            
            # Determine target database
            if target_db is None:
                target_db = self.db_name
            
            # Run psql to restore
            cmd = [
                'psql',
                '--host', str(self.db_host),
                '--port', str(self.db_port),
                '--username', self.db_user,
                '--dbname', target_db,
                '--file', str(restore_file),
                '--verbose'
            ]
            
            result = subprocess.run(cmd, env=env, capture_output=True, text=True)
            
            # Clean up decompressed file if created
            if backup_path.suffix == '.gz' and restore_file.exists():
                restore_file.unlink()
            
            if result.returncode != 0:
                logger.error(f"Database restore failed: {result.stderr}")
                return False
            
            logger.info(f"Database restored successfully to: {target_db}")
            return True
            
        except Exception as e:
            logger.error(f"Database restore failed: {e}")
            return False
    
    def create_blockchain_data_backup(self, backup_name: Optional[str] = None) -> str:
        """Create backup of blockchain data directory"""
        timestamp = datetime.now(timezone.utc).strftime('%Y%m%d_%H%M%S')
        
        if backup_name is None:
            backup_name = f"raziqon_blockchain_data_{timestamp}"
        else:
            backup_name = f"{backup_name}_{timestamp}"
        
        backup_file = self.local_backup_dir / f"{backup_name}.tar.gz"
        
        logger.info(f"Creating blockchain data backup: {backup_file}")
        
        try:
            # Create compressed tar archive
            cmd = [
                'tar',
                '-czf', str(backup_file),
                '-C', str(self.blockchain_data_dir.parent),
                self.blockchain_data_dir.name
            ]
            
            result = subprocess.run(cmd, capture_output=True, text=True)
            
            if result.returncode != 0:
                raise Exception(f"tar command failed: {result.stderr}")
            
            # Calculate checksum
            checksum = self._calculate_file_checksum(backup_file)
            
            # Create metadata
            metadata = {
                'backup_type': 'blockchain_data',
                'backup_name': backup_name,
                'timestamp': timestamp,
                'file_path': str(backup_file),
                'file_size': backup_file.stat().st_size,
                'checksum': checksum,
                'source_directory': str(self.blockchain_data_dir)
            }
            
            metadata_file = backup_file.with_suffix('.tar.gz.meta')
            with open(metadata_file, 'w') as f:
                json.dump(metadata, f, indent=2)
            
            logger.info(f"Blockchain data backup created: {backup_file}")
            logger.info(f"Backup size: {self._format_bytes(backup_file.stat().st_size)}")
            
            # Upload to S3 if configured
            if self.s3_client:
                self._upload_to_s3(backup_file, f"blockchain_data/{backup_name}.tar.gz")
                self._upload_to_s3(metadata_file, f"blockchain_data/{backup_name}.tar.gz.meta")
            
            return str(backup_file)
            
        except Exception as e:
            logger.error(f"Blockchain data backup failed: {e}")
            raise
    
    def restore_blockchain_data_backup(self, backup_file: str, target_dir: Optional[str] = None) -> bool:
        """Restore blockchain data from backup"""
        backup_path = Path(backup_file)
        
        if not backup_path.exists():
            # Try to download from S3
            if self.s3_client:
                s3_key = f"blockchain_data/{backup_path.name}"
                try:
                    self.s3_client.download_file(
                        self.s3_config['bucket'],
                        s3_key,
                        str(backup_path)
                    )
                    logger.info(f"Downloaded backup from S3: {s3_key}")
                except Exception as e:
                    logger.error(f"Failed to download backup from S3: {e}")
                    return False
            else:
                logger.error(f"Backup file not found: {backup_file}")
                return False
        
        logger.info(f"Restoring blockchain data from backup: {backup_path}")
        
        try:
            # Verify checksum
            metadata_file = backup_path.with_suffix(backup_path.suffix + '.meta')
            if metadata_file.exists():
                with open(metadata_file, 'r') as f:
                    metadata = json.load(f)
                
                expected_checksum = metadata.get('checksum')
                if expected_checksum:
                    actual_checksum = self._calculate_file_checksum(backup_path)
                    if actual_checksum != expected_checksum:
                        raise Exception("Backup file checksum verification failed")
                    logger.info("Backup file checksum verified")
            
            # Determine target directory
            if target_dir is None:
                target_dir = str(self.blockchain_data_dir.parent)
            
            # Extract backup
            cmd = [
                'tar',
                '-xzf', str(backup_path),
                '-C', target_dir
            ]
            
            result = subprocess.run(cmd, capture_output=True, text=True)
            
            if result.returncode != 0:
                logger.error(f"Failed to extract backup: {result.stderr}")
                return False
            
            logger.info(f"Blockchain data restored successfully to: {target_dir}")
            return True
            
        except Exception as e:
            logger.error(f"Blockchain data restore failed: {e}")
            return False
    
    def create_full_backup(self, backup_name: Optional[str] = None) -> Dict[str, str]:
        """Create full system backup (database + blockchain data)"""
        timestamp = datetime.now(timezone.utc).strftime('%Y%m%d_%H%M%S')
        
        if backup_name is None:
            backup_name = f"raziqon_full_backup_{timestamp}"
        
        logger.info(f"Creating full system backup: {backup_name}")
        
        results = {}
        
        try:
            # Create database backup
            db_backup = self.create_database_backup(f"{backup_name}_db")
            results['database'] = db_backup
            
            # Create blockchain data backup
            data_backup = self.create_blockchain_data_backup(f"{backup_name}_data")
            results['blockchain_data'] = data_backup
            
            # Create combined metadata
            full_metadata = {
                'backup_type': 'full_system',
                'backup_name': backup_name,
                'timestamp': timestamp,
                'components': results,
                'total_size': sum(Path(path).stat().st_size for path in results.values())
            }
            
            metadata_file = self.local_backup_dir / f"{backup_name}_full.meta"
            with open(metadata_file, 'w') as f:
                json.dump(full_metadata, f, indent=2)
            
            # Upload metadata to S3
            if self.s3_client:
                self._upload_to_s3(metadata_file, f"full_backups/{backup_name}_full.meta")
            
            logger.info(f"Full backup completed: {backup_name}")
            logger.info(f"Total size: {self._format_bytes(full_metadata['total_size'])}")
            
            return results
            
        except Exception as e:
            logger.error(f"Full backup failed: {e}")
            raise
    
    def list_backups(self, backup_type: Optional[str] = None) -> List[Dict[str, Any]]:
        """List available backups"""
        backups = []
        
        # List local backups
        for meta_file in self.local_backup_dir.glob('*.meta'):
            try:
                with open(meta_file, 'r') as f:
                    metadata = json.load(f)
                
                if backup_type is None or metadata.get('backup_type') == backup_type:
                    backups.append(metadata)
            except Exception as e:
                logger.warning(f"Failed to read metadata file {meta_file}: {e}")
        
        # List S3 backups if configured
        if self.s3_client:
            try:
                paginator = self.s3_client.get_paginator('list_objects_v2')
                
                for page in paginator.paginate(Bucket=self.s3_config['bucket']):
                    for obj in page.get('Contents', []):
                        if obj['Key'].endswith('.meta'):
                            try:
                                # Download and parse metadata
                                response = self.s3_client.get_object(
                                    Bucket=self.s3_config['bucket'],
                                    Key=obj['Key']
                                )
                                metadata = json.loads(response['Body'].read())
                                metadata['location'] = 's3'
                                metadata['s3_key'] = obj['Key']
                                
                                if backup_type is None or metadata.get('backup_type') == backup_type:
                                    backups.append(metadata)
                            except Exception as e:
                                logger.warning(f"Failed to read S3 metadata {obj['Key']}: {e}")
            except Exception as e:
                logger.warning(f"Failed to list S3 backups: {e}")
        
        # Sort by timestamp (newest first)
        backups.sort(key=lambda x: x.get('timestamp', ''), reverse=True)
        
        return backups
    
    def cleanup_old_backups(self, retention_days: int = 30) -> int:
        """Clean up old backups based on retention policy"""
        cutoff_date = datetime.now(timezone.utc).timestamp() - (retention_days * 24 * 60 * 60)
        deleted_count = 0
        
        logger.info(f"Cleaning up backups older than {retention_days} days")
        
        # Clean up local backups
        for backup_file in self.local_backup_dir.glob('*'):
            if backup_file.stat().st_mtime < cutoff_date:
                try:
                    backup_file.unlink()
                    deleted_count += 1
                    logger.info(f"Deleted old backup: {backup_file}")
                except Exception as e:
                    logger.warning(f"Failed to delete backup {backup_file}: {e}")
        
        # Clean up S3 backups if configured
        if self.s3_client:
            try:
                paginator = self.s3_client.get_paginator('list_objects_v2')
                
                for page in paginator.paginate(Bucket=self.s3_config['bucket']):
                    for obj in page.get('Contents', []):
                        if obj['LastModified'].timestamp() < cutoff_date:
                            try:
                                self.s3_client.delete_object(
                                    Bucket=self.s3_config['bucket'],
                                    Key=obj['Key']
                                )
                                deleted_count += 1
                                logger.info(f"Deleted old S3 backup: {obj['Key']}")
                            except Exception as e:
                                logger.warning(f"Failed to delete S3 backup {obj['Key']}: {e}")
            except Exception as e:
                logger.warning(f"Failed to cleanup S3 backups: {e}")
        
        logger.info(f"Cleaned up {deleted_count} old backups")
        return deleted_count
    
    def verify_backup_integrity(self, backup_path: str) -> bool:
        """Verify backup file integrity"""
        backup_file = Path(backup_path)
        metadata_file = backup_file.with_suffix(backup_file.suffix + '.meta')
        
        if not metadata_file.exists():
            logger.warning(f"No metadata file found for backup: {backup_path}")
            return False
        
        try:
            with open(metadata_file, 'r') as f:
                metadata = json.load(f)
            
            expected_checksum = metadata.get('checksum')
            if not expected_checksum:
                logger.warning(f"No checksum in metadata for backup: {backup_path}")
                return False
            
            actual_checksum = self._calculate_file_checksum(backup_file)
            
            if actual_checksum == expected_checksum:
                logger.info(f"Backup integrity verified: {backup_path}")
                return True
            else:
                logger.error(f"Backup integrity check failed: {backup_path}")
                return False
                
        except Exception as e:
            logger.error(f"Failed to verify backup integrity: {e}")
            return False
    
    def get_system_status(self) -> Dict[str, Any]:
        """Get system status for backup operations"""
        return {
            'disk_usage': {
                'backup_dir': self._get_disk_usage(self.local_backup_dir),
                'blockchain_data': self._get_disk_usage(self.blockchain_data_dir)
            },
            'database_status': self._check_database_connection(),
            's3_status': self._check_s3_connection() if self.s3_client else None,
            'backup_count': len(list(self.local_backup_dir.glob('*'))),
            'last_backup': self._get_last_backup_time()
        }
    
    # Helper methods
    
    def _upload_to_s3(self, file_path: Path, s3_key: str):
        """Upload file to S3"""
        try:
            self.s3_client.upload_file(
                str(file_path),
                self.s3_config['bucket'],
                s3_key
            )
            logger.info(f"Uploaded to S3: {s3_key}")
        except Exception as e:
            logger.error(f"Failed to upload to S3: {e}")
            raise
    
    def _calculate_file_checksum(self, file_path: Path) -> str:
        """Calculate SHA256 checksum of file"""
        sha256_hash = hashlib.sha256()
        with open(file_path, 'rb') as f:
            for chunk in iter(lambda: f.read(4096), b""):
                sha256_hash.update(chunk)
        return sha256_hash.hexdigest()
    
    def _format_bytes(self, bytes_value: int) -> str:
        """Format bytes in human readable format"""
        for unit in ['B', 'KB', 'MB', 'GB', 'TB']:
            if bytes_value < 1024.0:
                return f"{bytes_value:.2f} {unit}"
            bytes_value /= 1024.0
        return f"{bytes_value:.2f} PB"
    
    def _get_disk_usage(self, path: Path) -> Dict[str, Any]:
        """Get disk usage information"""
        try:
            usage = psutil.disk_usage(str(path))
            return {
                'total': usage.total,
                'used': usage.used,
                'free': usage.free,
                'percent': (usage.used / usage.total) * 100
            }
        except Exception:
            return {'error': 'Unable to get disk usage'}
    
    def _check_database_connection(self) -> Dict[str, Any]:
        """Check database connection"""
        try:
            cmd = [
                'pg_isready',
                '--host', str(self.db_host),
                '--port', str(self.db_port),
                '--username', self.db_user,
                '--dbname', self.db_name
            ]
            
            result = subprocess.run(cmd, capture_output=True, text=True)
            
            return {
                'connected': result.returncode == 0,
                'message': result.stdout.strip() if result.returncode == 0 else result.stderr.strip()
            }
        except Exception as e:
            return {'connected': False, 'error': str(e)}
    
    def _check_s3_connection(self) -> Dict[str, Any]:
        """Check S3 connection"""
        try:
            self.s3_client.head_bucket(Bucket=self.s3_config['bucket'])
            return {'connected': True, 'bucket': self.s3_config['bucket']}
        except Exception as e:
            return {'connected': False, 'error': str(e)}
    
    def _get_last_backup_time(self) -> Optional[str]:
        """Get timestamp of last backup"""
        backups = self.list_backups()
        if backups:
            return backups[0].get('timestamp')
        return None

def load_config(config_file: str) -> Dict[str, Any]:
    """Load configuration from file"""
    try:
        with open(config_file, 'r') as f:
            return json.load(f)
    except FileNotFoundError:
        logger.error(f"Configuration file not found: {config_file}")
        sys.exit(1)
    except json.JSONDecodeError as e:
        logger.error(f"Invalid JSON in configuration file: {e}")
        sys.exit(1)

def main():
    parser = argparse.ArgumentParser(description='Raziqon Blockchain Backup & Restore System')
    parser.add_argument('--config', '-c', default='backup-config.json', help='Configuration file')
    
    subparsers = parser.add_subparsers(dest='command', help='Available commands')
    
    # Database backup
    db_backup_parser = subparsers.add_parser('backup-db', help='Create database backup')
    db_backup_parser.add_argument('--name', help='Backup name')
    
    # Database restore
    db_restore_parser = subparsers.add_parser('restore-db', help='Restore database backup')
    db_restore_parser.add_argument('backup_file', help='Backup file path')
    db_restore_parser.add_argument('--target-db', help='Target database name')
    
    # Blockchain data backup
    data_backup_parser = subparsers.add_parser('backup-data', help='Create blockchain data backup')
    data_backup_parser.add_argument('--name', help='Backup name')
    
    # Blockchain data restore
    data_restore_parser = subparsers.add_parser('restore-data', help='Restore blockchain data backup')
    data_restore_parser.add_argument('backup_file', help='Backup file path')
    data_restore_parser.add_argument('--target-dir', help='Target directory')
    
    # Full backup
    full_backup_parser = subparsers.add_parser('backup-full', help='Create full system backup')
    full_backup_parser.add_argument('--name', help='Backup name')
    
    # List backups
    list_parser = subparsers.add_parser('list', help='List available backups')
    list_parser.add_argument('--type', choices=['database', 'blockchain_data', 'full_system'], help='Filter by backup type')
    list_parser.add_argument('--format', choices=['table', 'json'], default='table', help='Output format')
    
    # Cleanup
    cleanup_parser = subparsers.add_parser('cleanup', help='Clean up old backups')
    cleanup_parser.add_argument('--retention-days', type=int, default=30, help='Retention period in days')
    
    # Verify
    verify_parser = subparsers.add_parser('verify', help='Verify backup integrity')
    verify_parser.add_argument('backup_file', help='Backup file path')
    
    # Status
    status_parser = subparsers.add_parser('status', help='Show system status')
    
    args = parser.parse_args()
    
    if not args.command:
        parser.print_help()
        sys.exit(1)
    
    # Load configuration
    config = load_config(args.config)
    
    # Initialize manager
    manager = BackupRestoreManager(config)
    
    try:
        if args.command == 'backup-db':
            backup_path = manager.create_database_backup(args.name)
            print(f"Database backup created: {backup_path}")
        
        elif args.command == 'restore-db':
            success = manager.restore_database_backup(args.backup_file, args.target_db)
            if success:
                print("Database restore completed successfully")
            else:
                print("Database restore failed")
                sys.exit(1)
        
        elif args.command == 'backup-data':
            backup_path = manager.create_blockchain_data_backup(args.name)
            print(f"Blockchain data backup created: {backup_path}")
        
        elif args.command == 'restore-data':
            success = manager.restore_blockchain_data_backup(args.backup_file, args.target_dir)
            if success:
                print("Blockchain data restore completed successfully")
            else:
                print("Blockchain data restore failed")
                sys.exit(1)
        
        elif args.command == 'backup-full':
            results = manager.create_full_backup(args.name)
            print("Full backup completed:")
            for component, path in results.items():
                print(f"  {component}: {path}")
        
        elif args.command == 'list':
            backups = manager.list_backups(args.type)
            
            if args.format == 'json':
                print(json.dumps(backups, indent=2))
            else:
                print(f"{'Name':<30} {'Type':<15} {'Timestamp':<20} {'Size':<10}")
                print("-" * 80)
                for backup in backups:
                    size = manager._format_bytes(backup.get('file_size', 0))
                    print(f"{backup.get('backup_name', 'N/A'):<30} "
                          f"{backup.get('backup_type', 'N/A'):<15} "
                          f"{backup.get('timestamp', 'N/A'):<20} "
                          f"{size:<10}")
        
        elif args.command == 'cleanup':
            deleted_count = manager.cleanup_old_backups(args.retention_days)
            print(f"Cleaned up {deleted_count} old backups")
        
        elif args.command == 'verify':
            is_valid = manager.verify_backup_integrity(args.backup_file)
            if is_valid:
                print("Backup integrity verification passed")
            else:
                print("Backup integrity verification failed")
                sys.exit(1)
        
        elif args.command == 'status':
            status = manager.get_system_status()
            print(json.dumps(status, indent=2))
    
    except Exception as e:
        logger.error(f"Command failed: {e}")
        sys.exit(1)

if __name__ == '__main__':
    main()
