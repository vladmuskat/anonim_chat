{ config, lib, pkgs, ... }:

with lib;

let
  cfg = config.services.anonim-chat;
in {
  options.services.anonim-chat = {
    enable = mkEnableOption "Anonymous chat application";
    
    domain = mkOption {
      type = types.str;
      default = "_"; 
      example = "chat.example.com";
      description = "Domain for nginx";
    };
    
    backend = {
      package = mkOption {
        type = types.package;
        description = "Backend package from flake";
      };
      
      port = mkOption {
        type = types.port;
        default = 8080;
      };
    };

    frontend = {
      package = mkOption {
        type = types.package;
        description = "Frontend package from flake";
      };
    };
    
    database = {
      name = mkOption {
        type = types.str;
        default = "anonim_chat";
      };
      
      user = mkOption {
        type = types.str;
        default = "anonim_chat";
      };
    };
  };
  
  config = mkIf cfg.enable {
    # User
    users.users.anonim-chat = {
      isSystemUser = true;
      group = "anonim-chat";
    };
    users.groups.anonim-chat = {};
    
    # PostgreSQL
    services.postgresql = {
      enable = true;
      ensureDatabases = [ cfg.database.name ];
      ensureUsers = [{
        name = cfg.database.user;
        ensureDBOwnership = true;
      }];
    };
    
    services.nats = {
      enable = true;
      jetstream = true;
      settings = {
        port = 4222;
        http_port = 8222;
      };
    };
    
    # Migrations
    systemd.services.anonim-chat-migrate = {
      wantedBy = [ "multi-user.target" ];
      after = [ "postgresql.service" ];
      before = [ "anonim-chat-backend.service" ];
      
      serviceConfig = {
        Type = "oneshot";
        User = "anonim-chat";
        RemainAfterExit = true;
        Environment = "DATABASE_URL=postgresql://${cfg.database.user}:@/${cfg.database.name}?host=/run/postgresql";
        ExecStart = "${pkgs.sqlx-cli}/bin/sqlx migrate run --source ${cfg.backend.package}/share/migrations";
      };
    };
    
    # Backend
    systemd.services.anonim-chat-backend = {
      wantedBy = [ "multi-user.target" ];
      after = [ "postgresql.service" "nats.service" ];
      requires = [ "postgresql.service" "nats.service" ];
      
      serviceConfig = {
        Type = "simple";
        User = "anonim-chat";
        Restart = "on-failure";
        
        Environment = [
          "DATABASE_URL=postgresql://${cfg.database.user}:@/${cfg.database.name}?host=/run/postgresql"
          "NATS_URL=nats://localhost:4222"
          "SERVER_HOST=0.0.0.0"
          "SERVER_PORT=${toString cfg.backend.port}"
          "RUST_LOG=info"
        ];
        
        ExecStart = "${cfg.backend.package}/bin/backend";
      };
    };
    
    # Nginx
    services.nginx = {
      enable = true;
      virtualHosts.${cfg.domain} = {

        root = "${cfg.frontend.package}/share/www";
        
        locations."/" = {
          tryFiles = "$uri $uri/ /index.html";
        };
        
        locations."/ws" = {
          proxyPass = "http://127.0.0.1:${toString cfg.backend.port}";
          proxyWebsockets = true;
        };
        
        locations."/health" = {
          proxyPass = "http://127.0.0.1:${toString cfg.backend.port}";
        };
      };
    };
    
    networking.firewall.allowedTCPPorts = [ 80 443 ];
  };
}