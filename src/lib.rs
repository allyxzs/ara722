//! ARA 722 — Refatoração Assistida.
//! Mede o código (funções longas, complexidade, duplicação, números
//! mágicos, aninhamento), monta um plano de passos numerados e
//! verificáveis e aplica só as transformações seguras. Só stdlib,
//! tudo local.

pub mod web;

pub const VERSAO: &str = "1.0.0";
pub const PORTA: u16 = 7220;
pub const DEMO_CODIGO: &str = include_str!("../exemplo/codigo.rs");

#[derive(Debug, Clone, PartialEq)]
pub struct Funcao {
    pub nome: String,
    pub inicio: usize,
    pub linhas: usize,
    pub complexidade: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Passo {
    pub ordem: usize,
    pub titulo: String,
    pub motivo: String,
    pub risco: &'static str,
    pub verificacao: &'static str,
    pub prioridade: usize,
}

#[derive(Debug, Clone, PartialEq)]
pub struct Analise {
    pub linhas: usize,
    pub linhas_codigo: usize,
    pub funcoes: Vec<Funcao>,
    pub profundidade_max: usize,
    pub duplicadas: usize,
    pub linhas_longas: usize,
    pub numeros_magicos: usize,
    pub complexidade_total: usize,
    pub plano: Vec<Passo>,
}

fn nome_funcao(linha: &str) -> Option<String> {
    let t = linha.trim_start();
    for prefixo in ["pub fn ", "fn ", "def ", "func ", "function ", "pub async fn ", "async fn "] {
        if let Some(resto) = t.strip_prefix(prefixo) {
            let nome: String = resto
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_')
                .collect();
            if !nome.is_empty() {
                return Some(nome);
            }
        }
    }
    None
}

fn complexidade_linha(linha: &str) -> usize {
    let mut n = 0;
    for palavra in linha.split(|c: char| !c.is_alphanumeric() && c != '_') {
        if matches!(palavra, "if" | "for" | "while" | "match" | "case" | "elif" | "catch") {
            n += 1;
        }
    }
    n + linha.matches("&&").count() + linha.matches("||").count()
}

fn numeros_magicos_linha(linha: &str) -> usize {
    let t = linha.trim_start();
    if t.starts_with("const ") || t.starts_with("static ") || t.starts_with("//") {
        return 0;
    }
    // ignora dígitos dentro de strings e de identificadores (i32, v2…)
    let mut limpa = String::new();
    let mut em_string = false;
    for c in linha.chars() {
        if c == '"' {
            em_string = !em_string;
            limpa.push(' ');
        } else if em_string {
            limpa.push(' ');
        } else {
            limpa.push(c);
        }
    }
    let chars: Vec<char> = limpa.chars().collect();
    let mut n = 0;
    let mut i = 0;
    while i < chars.len() {
        if chars[i].is_ascii_digit()
            && (i == 0 || !(chars[i - 1].is_alphanumeric() || chars[i - 1] == '_'))
        {
            let mut atual = String::new();
            while i < chars.len() && chars[i].is_ascii_digit() {
                atual.push(chars[i]);
                i += 1;
            }
            if atual.parse::<i64>().map(|v| v > 2).unwrap_or(false) {
                n += 1;
            }
        } else {
            i += 1;
        }
    }
    n
}

pub fn analisar(texto: &str) -> Analise {
    let linhas: Vec<&str> = texto.lines().collect();
    let linhas_codigo = linhas.iter().filter(|l| !l.trim().is_empty()).count();

    // funções: do cabeçalho até o próximo cabeçalho (aproximação honesta)
    let mut inicios: Vec<(usize, String)> = Vec::new();
    for (i, linha) in linhas.iter().enumerate() {
        if let Some(nome) = nome_funcao(linha) {
            inicios.push((i + 1, nome));
        }
    }
    let mut funcoes = Vec::new();
    for (idx, (inicio, nome)) in inicios.iter().enumerate() {
        let fim = inicios.get(idx + 1).map(|(i, _)| i - 1).unwrap_or(linhas.len());
        let trecho = &linhas[inicio - 1..fim.min(linhas.len())];
        funcoes.push(Funcao {
            nome: nome.clone(),
            inicio: *inicio,
            linhas: trecho.iter().filter(|l| !l.trim().is_empty()).count(),
            complexidade: 1 + trecho.iter().map(|l| complexidade_linha(l)).sum::<usize>(),
        });
    }

    let mut profundidade = 0isize;
    let mut profundidade_max = 0usize;
    for linha in &linhas {
        profundidade += linha.matches('{').count() as isize;
        profundidade_max = profundidade_max.max(profundidade.max(0) as usize);
        profundidade -= linha.matches('}').count() as isize;
        if profundidade < 0 {
            profundidade = 0;
        }
    }

    let mut contagem: Vec<(&str, usize)> = Vec::new();
    for linha in &linhas {
        let t = linha.trim();
        if t.len() > 12 {
            if let Some(par) = contagem.iter_mut().find(|(k, _)| *k == t) {
                par.1 += 1;
            } else {
                contagem.push((t, 1));
            }
        }
    }
    let duplicadas: usize = contagem.iter().map(|(_, n)| n.saturating_sub(1)).sum();
    let linhas_longas = linhas.iter().filter(|l| l.chars().count() > 100).count();
    let numeros_magicos: usize = linhas.iter().map(|l| numeros_magicos_linha(l)).sum();
    let complexidade_total: usize = funcoes.iter().map(|f| f.complexidade).sum();

    let mut passos: Vec<Passo> = Vec::new();
    let mut empurrar = |titulo: String, motivo: String, risco, verificacao, prioridade| {
        passos.push(Passo { ordem: 0, titulo, motivo, risco, verificacao, prioridade });
    };
    for f in &funcoes {
        if f.linhas > 30 {
            empurrar(
                format!("Extrair trechos de `{}`", f.nome),
                format!("função com {} linhas de código (linha {})", f.linhas, f.inicio),
                "médio", "rodar os testes antes e depois de cada extração", f.linhas,
            );
        }
        if f.complexidade > 10 {
            empurrar(
                format!("Desaninhar decisões de `{}`", f.nome),
                format!("complexidade {} — guardas de retorno e tabela de casos", f.complexidade),
                "médio", "um teste por ramo antes de mexer", f.complexidade * 3,
            );
        }
    }
    if profundidade_max > 4 {
        empurrar(
            "Aplanar o aninhamento".into(),
            format!("profundidade máxima de {} chaves", profundidade_max),
            "baixo", "testes do caminho feliz e dos desvios", profundidade_max * 6,
        );
    }
    if duplicadas >= 3 {
        empurrar(
            "Juntar linhas repetidas numa função".into(),
            format!("{} linhas duplicadas além da primeira ocorrência", duplicadas),
            "baixo", "comparar a saída antes/depois", duplicadas * 5,
        );
    }
    if numeros_magicos >= 5 {
        empurrar(
            "Nomear os números mágicos".into(),
            format!("{} números soltos viram constantes com nome", numeros_magicos),
            "baixo", "compilar e rodar os testes", numeros_magicos * 2,
        );
    }
    if linhas_longas > 0 {
        empurrar(
            "Quebrar linhas longas".into(),
            format!("{} linha(s) acima de 100 caracteres", linhas_longas),
            "baixo", "só formatação: diff deve ser visual", linhas_longas * 2,
        );
    }
    passos.sort_by(|a, b| b.prioridade.cmp(&a.prioridade).then(a.titulo.cmp(&b.titulo)));
    for (i, p) in passos.iter_mut().enumerate() {
        p.ordem = i + 1;
    }

    Analise {
        linhas: linhas.len(),
        linhas_codigo,
        funcoes,
        profundidade_max,
        duplicadas,
        linhas_longas,
        numeros_magicos,
        complexidade_total,
        plano: passos,
    }
}

/// Transformações seguras e mecânicas: apara fim de linha, troca tab
/// inicial por 4 espaços, colapsa linhas vazias repetidas e garante
/// quebra final. Devolve (texto novo, linhas alteradas).
pub fn aplicar_seguro(texto: &str) -> (String, usize) {
    let mut saida: Vec<String> = Vec::new();
    let mut alteradas = 0usize;
    let mut vazia_anterior = false;
    for linha in texto.lines() {
        let mut nova = linha.trim_end().to_string();
        while let Some(resto) = nova.strip_prefix('\t') {
            nova = format!("    {}", resto);
        }
        if nova.trim().is_empty() {
            if vazia_anterior {
                alteradas += 1;
                continue;
            }
            vazia_anterior = true;
        } else {
            vazia_anterior = false;
        }
        if nova != linha {
            alteradas += 1;
        }
        saida.push(nova);
    }
    let mut resultado = saida.join("\n");
    if !resultado.is_empty() {
        resultado.push('\n');
    }
    (resultado, alteradas)
}

pub fn demo() -> Analise {
    analisar(DEMO_CODIGO)
}

fn escapar(s: &str) -> String {
    s.replace('\\', "\\\\").replace('"', "\\\"").replace('\n', "\\n")
}

pub fn analise_json(a: &Analise) -> String {
    let funcoes: Vec<String> = a
        .funcoes
        .iter()
        .map(|f| format!(
            "{{\"nome\":\"{}\",\"inicio\":{},\"linhas\":{},\"complexidade\":{}}}",
            escapar(&f.nome), f.inicio, f.linhas, f.complexidade
        ))
        .collect();
    let plano: Vec<String> = a
        .plano
        .iter()
        .map(|p| format!(
            "{{\"ordem\":{},\"titulo\":\"{}\",\"motivo\":\"{}\",\"risco\":\"{}\",\"verificacao\":\"{}\",\"prioridade\":{}}}",
            p.ordem, escapar(&p.titulo), escapar(&p.motivo), p.risco, escapar(p.verificacao), p.prioridade
        ))
        .collect();
    format!(
        "{{\"linhas\":{},\"linhas_codigo\":{},\"funcoes\":[{}],\"profundidade_max\":{},\"duplicadas\":{},\"linhas_longas\":{},\"numeros_magicos\":{},\"complexidade_total\":{},\"plano\":[{}]}}",
        a.linhas, a.linhas_codigo, funcoes.join(","), a.profundidade_max, a.duplicadas,
        a.linhas_longas, a.numeros_magicos, a.complexidade_total, plano.join(",")
    )
}

/// Extrai o campo string "codigo" de um JSON simples (com escapes).
pub fn extrair_codigo_json(corpo: &str) -> Option<String> {
    let inicio = corpo.find("\"codigo\"")?;
    let resto = &corpo[inicio + 8..];
    let aspas = resto.find('"')?;
    let mut chars = resto[aspas + 1..].chars();
    let mut saida = String::new();
    while let Some(c) = chars.next() {
        match c {
            '"' => return Some(saida),
            '\\' => match chars.next()? {
                'n' => saida.push('\n'),
                't' => saida.push('\t'),
                'r' => saida.push('\r'),
                '"' => saida.push('"'),
                '\\' => saida.push('\\'),
                '/' => saida.push('/'),
                'u' => {
                    let hex: String = chars.by_ref().take(4).collect();
                    if let Some(ch) = u32::from_str_radix(&hex, 16).ok().and_then(char::from_u32) {
                        saida.push(ch);
                    }
                }
                outro => saida.push(outro),
            },
            outro => saida.push(outro),
        }
    }
    None
}

pub fn grafico_svg(a: &Analise) -> String {
    let itens: [(&str, usize); 6] = [
        ("complexidade total", a.complexidade_total),
        ("números mágicos", a.numeros_magicos),
        ("profundidade máxima", a.profundidade_max),
        ("linhas duplicadas", a.duplicadas),
        ("linhas longas", a.linhas_longas),
        ("passos do plano", a.plano.len()),
    ];
    let maximo = itens.iter().map(|(_, n)| *n).max().unwrap_or(1).max(1);
    let mut s = String::from(
        "<svg xmlns=\"http://www.w3.org/2000/svg\" width=\"820\" height=\"460\" viewBox=\"0 0 820 460\">\n",
    );
    s.push_str("<rect width=\"820\" height=\"460\" fill=\"#a9743f\"/>\n");
    for x in (0..820).step_by(118) {
        s.push_str(&format!("<line x1=\"{x}\" y1=\"0\" x2=\"{x}\" y2=\"460\" stroke=\"#8a5a2e\" stroke-width=\"4\"/>\n"));
    }
    s.push_str("<text x=\"48\" y=\"60\" font-family=\"Georgia\" font-size=\"30\" fill=\"#2e1c0e\">Bancada — medidas da peça</text>\n");
    s.push_str(&format!(
        "<text x=\"48\" y=\"90\" font-family=\"monospace\" font-size=\"16\" fill=\"#3d2812\">{} linhas · {} funções · {} passos numerados</text>\n",
        a.linhas, a.funcoes.len(), a.plano.len()
    ));
    let mut y = 126;
    for (nome, n) in itens {
        let w = 400 * n / maximo;
        s.push_str(&format!("<text x=\"48\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#2e1c0e\">{}</text>\n", y + 18, nome));
        s.push_str(&format!("<rect x=\"300\" y=\"{y}\" width=\"{w}\" height=\"24\" fill=\"#e8c98f\" stroke=\"#6e4a22\"/>\n"));
        s.push_str(&format!("<text x=\"{}\" y=\"{}\" font-family=\"monospace\" font-size=\"15\" fill=\"#2e1c0e\">{}</text>\n", 308 + w, y + 18, n));
        y += 46;
    }
    s.push_str("</svg>\n");
    s
}
