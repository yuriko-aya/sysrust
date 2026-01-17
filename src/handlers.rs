use axum::{
    extract::{Path, Query},
    http::StatusCode,
    response::{IntoResponse, Json},
};
use serde::{Deserialize, Serialize};
use std::process::Command;

use crate::system;

// System Info Handlers
pub async fn get_system_info() -> impl IntoResponse {
    let info = system::get_system_info();
    Json(info)
}

pub async fn get_disk_usage() -> impl IntoResponse {
    let disks = system::get_disk_info();
    Json(disks)
}

pub async fn get_cpu_usage() -> impl IntoResponse {
    let cpu = system::get_cpu_info();
    Json(cpu)
}

pub async fn get_memory_usage() -> impl IntoResponse {
    let memory = system::get_memory_info();
    Json(memory)
}

// Systemd Service Handlers
#[derive(Debug, Serialize)]
pub struct ServiceResponse {
    pub service: String,
    pub success: bool,
    pub message: String,
}

pub async fn start_service(Path(service): Path<String>) -> impl IntoResponse {
    execute_systemctl_command(&service, "start").await
}

pub async fn stop_service(Path(service): Path<String>) -> impl IntoResponse {
    execute_systemctl_command(&service, "stop").await
}

pub async fn restart_service(Path(service): Path<String>) -> impl IntoResponse {
    execute_systemctl_command(&service, "restart").await
}

pub async fn service_status(Path(service): Path<String>) -> impl IntoResponse {
    let output = Command::new("systemctl")
        .args(["status", &service])
        .output();

    match output {
        Ok(output) => {
            let stdout = String::from_utf8_lossy(&output.stdout).to_string();
            let stderr = String::from_utf8_lossy(&output.stderr).to_string();
            
            Json(serde_json::json!({
                "service": service,
                "status": stdout,
                "error": stderr,
                "success": output.status.success(),
            }))
        }
        Err(e) => Json(serde_json::json!({
            "service": service,
            "success": false,
            "error": e.to_string(),
        })),
    }
}

async fn execute_systemctl_command(service: &str, action: &str) -> impl IntoResponse {
    let output = Command::new("systemctl")
        .args([action, service])
        .output();

    match output {
        Ok(output) => {
            let success = output.status.success();
            let message = if success {
                format!("Successfully {}ed service: {}", action, service)
            } else {
                String::from_utf8_lossy(&output.stderr).to_string()
            };

            let status = if success {
                StatusCode::OK
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };

            (
                status,
                Json(ServiceResponse {
                    service: service.to_string(),
                    success,
                    message,
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ServiceResponse {
                service: service.to_string(),
                success: false,
                message: e.to_string(),
            }),
        ),
    }
}

// Package Installation Handler
#[derive(Debug, Deserialize)]
pub struct InstallPackageRequest {
    pub package: String,
    pub manager: Option<String>, // "apt" or "dnf"
}

#[derive(Debug, Serialize)]
pub struct PackageResponse {
    pub package: String,
    pub success: bool,
    pub message: String,
}

pub async fn install_package(
    Json(payload): Json<InstallPackageRequest>,
) -> impl IntoResponse {
    // Detect package manager if not specified
    let manager = payload.manager.unwrap_or_else(|| {
        if std::path::Path::new("/usr/bin/apt").exists() {
            "apt".to_string()
        } else if std::path::Path::new("/usr/bin/dnf").exists() {
            "dnf".to_string()
        } else {
            "unknown".to_string()
        }
    });

    let output = match manager.as_str() {
        "apt" => Command::new("apt")
            .args(["install", "-y", &payload.package])
            .output(),
        "dnf" => Command::new("dnf")
            .args(["install", "-y", &payload.package])
            .output(),
        _ => {
            return (
                StatusCode::BAD_REQUEST,
                Json(PackageResponse {
                    package: payload.package,
                    success: false,
                    message: "Unsupported package manager".to_string(),
                }),
            );
        }
    };

    match output {
        Ok(output) => {
            let success = output.status.success();
            let message = if success {
                format!("Successfully installed package: {}", payload.package)
            } else {
                String::from_utf8_lossy(&output.stderr).to_string()
            };

            let status = if success {
                StatusCode::OK
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };

            (
                status,
                Json(PackageResponse {
                    package: payload.package,
                    success,
                    message,
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(PackageResponse {
                package: payload.package,
                success: false,
                message: e.to_string(),
            }),
        ),
    }
}

// Process Management Handler
#[derive(Debug, Serialize)]
pub struct ProcessResponse {
    pub pid: i32,
    pub success: bool,
    pub message: String,
}

pub async fn kill_process(Path(pid): Path<i32>) -> impl IntoResponse {
    let output = Command::new("kill")
        .args(["-9", &pid.to_string()])
        .output();

    match output {
        Ok(output) => {
            let success = output.status.success();
            let message = if success {
                format!("Successfully killed process with PID: {}", pid)
            } else {
                String::from_utf8_lossy(&output.stderr).to_string()
            };

            let status = if success {
                StatusCode::OK
            } else {
                StatusCode::INTERNAL_SERVER_ERROR
            };

            (
                status,
                Json(ProcessResponse {
                    pid,
                    success,
                    message,
                }),
            )
        }
        Err(e) => (
            StatusCode::INTERNAL_SERVER_ERROR,
            Json(ProcessResponse {
                pid,
                success: false,
                message: e.to_string(),
            }),
        ),
    }
}

// Log File Handler
#[derive(Debug, Deserialize)]
pub struct LogsQuery {
    pub file: String,
    pub lines: Option<usize>,
}

#[derive(Debug, Serialize)]
pub struct LogsResponse {
    pub file: String,
    pub content: String,
    pub success: bool,
}

pub async fn get_logs(Query(params): Query<LogsQuery>) -> impl IntoResponse {
    let lines = params.lines.unwrap_or(100);
    
    let output = Command::new("tail")
        .args(["-n", &lines.to_string(), &params.file])
        .output();

    match output {
        Ok(output) => {
            if output.status.success() {
                let content = String::from_utf8_lossy(&output.stdout).to_string();
                Json(LogsResponse {
                    file: params.file,
                    content,
                    success: true,
                })
            } else {
                let error = String::from_utf8_lossy(&output.stderr).to_string();
                Json(LogsResponse {
                    file: params.file,
                    content: error,
                    success: false,
                })
            }
        }
        Err(e) => Json(LogsResponse {
            file: params.file,
            content: e.to_string(),
            success: false,
        }),
    }
}
