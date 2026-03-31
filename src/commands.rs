use git2::Repository;
use std::env;
use std::fs;
use std::process::Command;

fn get_env_var(key: &str, default: &str) -> String {
    env::var(key).unwrap_or_else(|_| default.to_string())
}

pub fn run_tests() -> bool {
    let repo_dir = get_env_var("REPO_DIR", "gastik_test_repo");
    exist_path();
    println!("Ejecutando pnpm install...");
    let install_output = Command::new("pnpm")
        .arg("install")
        .current_dir(&repo_dir)
        .output()
        .expect("Error al ejecutar pnpm install");
    println!("{}", String::from_utf8_lossy(&install_output.stdout));
    if !install_output.status.success() {
        eprintln!("❌ pnpm install falló");
        return false;
    }
    println!("Ejecutando tests...");
    let test_output = Command::new("pnpm")
        .args(["test"])
        .current_dir(&repo_dir)
        .output()
        .expect("Error al ejecutar tests");
    println!("{}", String::from_utf8_lossy(&test_output.stdout));
    println!("{}", String::from_utf8_lossy(&test_output.stderr));
    test_output.status.success()
}

pub fn exist_path() {
    let github_url = get_env_var("GITHUB_URL", "https://github.com/Zino243/gastik");
    let repo_dir = get_env_var("REPO_DIR", "gastik_test_repo");
    let git_token = env::var("GIT_TOKEN").ok();

    if fs::metadata(&repo_dir).is_ok() {
        println!("Eliminando directorio existente...");
        fs::remove_dir_all(&repo_dir).expect("Error al eliminar directorio");
        exist_path();
        return;
    }

    if fs::metadata(&repo_dir).is_err() {
        println!("No existe directorio...");
        println!("Descargando directorio...");
        let url = if let Some(token) = git_token {
            let github_url = github_url.strip_prefix("https://").unwrap_or(&github_url);
            format!("https://{}@{}", token, github_url)
        } else {
            github_url
        };
        match Repository::clone(&url, &repo_dir) {
            Ok(_) => println!("Clonado exitoso"),
            Err(e) => eprintln!("Error: {}", e),
        }
        return;
    }
}

// pub fn get_current_branch(repo: &Repository) -> String {
//     let head = repo.head().expect("Error al obtener HEAD");
//     head.shorthand()
//         .map(|s| s.to_string())
//         .unwrap_or_else(|| "HEAD detachada".to_string())
// }

// pub fn change_branch(repo: &mut Repository, branch_name: &str) -> Result<(), git2::Error> {
//     let remote_branch_name = format!("origin/{}", branch_name);
//     let remote_ref = repo.find_reference(&remote_branch_name)?;
//     let commit = remote_ref.peel_to_commit()?;
//     repo.branch(branch_name, &commit, false)?;
//     repo.set_head(&format!("refs/heads/{}", branch_name))?;
//     repo.checkout_head(None)?;
//     Ok(())
// }
