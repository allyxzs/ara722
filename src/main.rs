//! CLI e servidor local do ARA 722 — só 127.0.0.1, sem rede externa.
use std::io::{Read, Write};
use std::net::TcpListener;
use std::process::ExitCode;

use ara722::web::PAGINA;
use ara722::{analisar, analise_json, aplicar_seguro, demo, extrair_codigo_json, grafico_svg, PORTA, VERSAO};

const AJUDA: &str = "ARA 722 — Refatoração Assistida (código limpo em passos verificados)
Uso: ara722 <comando>
  demo                       demo determinística offline
  analisar <arquivo>         medidas + plano numerado
  aplicar <arquivo>          transformações seguras (imprime o resultado)
  grafico [arquivo.svg]      gráfico das medidas da demo
  serve                      interface web em http://127.0.0.1:7220/
  --version | --help
";

fn imprimir(a: &ara722::Analise) {
    println!(
        "{} linhas ({} de código) · {} funções · complexidade total {}",
        a.linhas, a.linhas_codigo, a.funcoes.len(), a.complexidade_total
    );
    for f in &a.funcoes {
        println!("  função {} (linha {}): {} linhas, complexidade {}", f.nome, f.inicio, f.linhas, f.complexidade);
    }
    println!(
        "profundidade máxima {} · duplicadas {} · linhas longas {} · números mágicos {}",
        a.profundidade_max, a.duplicadas, a.linhas_longas, a.numeros_magicos
    );
    println!("plano de refatoração ({} passos):", a.plano.len());
    for p in &a.plano {
        println!("  {}. {} — {} [risco {}; verificar: {}]", p.ordem, p.titulo, p.motivo, p.risco, p.verificacao);
    }
}

fn responder(stream: &mut std::net::TcpStream, status: &str, tipo: &str, corpo: &str) {
    let resposta = format!(
        "HTTP/1.1 {status}\r\nContent-Type: {tipo}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{corpo}",
        corpo.len()
    );
    let _ = stream.write_all(resposta.as_bytes());
}

fn servir() {
    let ouvinte = TcpListener::bind(("127.0.0.1", PORTA)).expect("porta 7220 livre");
    println!("ARA 722 na bancada: http://127.0.0.1:{PORTA}/ (Ctrl+C para guardar as ferramentas)");
    for fluxo in ouvinte.incoming() {
        let mut stream = match fluxo {
            Ok(s) => s,
            Err(_) => continue,
        };
        let mut buf = [0u8; 65536];
        let n = stream.read(&mut buf).unwrap_or(0);
        let pedido = String::from_utf8_lossy(&buf[..n]).to_string();
        let primeira = pedido.lines().next().unwrap_or("").to_string();
        let corpo = pedido.split("\r\n\r\n").nth(1).unwrap_or("").to_string();
        if primeira.starts_with("GET / ") || primeira.starts_with("GET / HTTP") {
            responder(&mut stream, "200 OK", "text/html; charset=utf-8", PAGINA);
        } else if primeira.starts_with("GET /api/health") {
            responder(&mut stream, "200 OK", "application/json",
                &format!("{{\"ok\":true,\"agente\":\"ara722\",\"versao\":\"{VERSAO}\",\"porta\":{PORTA}}}"));
        } else if primeira.starts_with("GET /api/demo") {
            responder(&mut stream, "200 OK", "application/json", &analise_json(&demo()));
        } else if primeira.starts_with("POST /api/analisar") {
            let codigo = extrair_codigo_json(&corpo).unwrap_or(corpo);
            responder(&mut stream, "200 OK", "application/json", &analise_json(&analisar(&codigo)));
        } else {
            responder(&mut stream, "404 Not Found", "application/json", "{\"erro\":\"rota não encontrada\"}");
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let cmd = args.first().map(|s| s.as_str()).unwrap_or("--help");
    match cmd {
        "--help" | "-h" | "ajuda" => print!("{AJUDA}"),
        "--version" => println!("ara722 {VERSAO}"),
        "demo" => {
            println!("Demo da bancada (exemplo/codigo.rs):");
            imprimir(&demo());
        }
        "analisar" => match args.get(1) {
            Some(caminho) => match std::fs::read_to_string(caminho) {
                Ok(texto) => imprimir(&analisar(&texto)),
                Err(e) => {
                    eprintln!("não consegui ler {caminho}: {e}");
                    return ExitCode::from(2);
                }
            },
            None => {
                eprintln!("uso: ara722 analisar <arquivo>");
                return ExitCode::from(2);
            }
        },
        "aplicar" => match args.get(1) {
            Some(caminho) => match std::fs::read_to_string(caminho) {
                Ok(texto) => {
                    let (novo, alteradas) = aplicar_seguro(&texto);
                    eprintln!("{alteradas} linha(s) ajustadas com segurança");
                    print!("{novo}");
                }
                Err(e) => {
                    eprintln!("não consegui ler {caminho}: {e}");
                    return ExitCode::from(2);
                }
            },
            None => {
                eprintln!("uso: ara722 aplicar <arquivo>");
                return ExitCode::from(2);
            }
        },
        "grafico" => {
            let destino = args.get(1).map(|s| s.as_str()).unwrap_or("assets/grafico.svg");
            if let Some(pai) = std::path::Path::new(destino).parent() {
                if !pai.as_os_str().is_empty() {
                    let _ = std::fs::create_dir_all(pai);
                }
            }
            match std::fs::write(destino, grafico_svg(&demo())) {
                Ok(()) => println!("grafico escrito em {destino}"),
                Err(e) => {
                    eprintln!("não consegui escrever {destino}: {e}");
                    return ExitCode::from(2);
                }
            }
        }
        "serve" => servir(),
        outro => {
            eprintln!("comando desconhecido: {outro}\n{AJUDA}");
            return ExitCode::from(2);
        }
    }
    ExitCode::SUCCESS
}
