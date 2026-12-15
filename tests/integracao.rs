use ara722::{analisar, analise_json, aplicar_seguro, demo, extrair_codigo_json, grafico_svg};

#[test]
fn demo_valores_conferidos() {
    let a = demo();
    assert_eq!(a.linhas, 38);
    assert_eq!(a.funcoes.len(), 2);
    assert_eq!(a.complexidade_total, 15);
    assert_eq!(a.numeros_magicos, 25);
    assert_eq!(a.duplicadas, 3);
    assert_eq!(a.profundidade_max, 5);
    assert_eq!(a.plano.len(), 6);
    assert_eq!(a.plano[0].ordem, 1);
    assert!(a.plano[0].titulo.contains("números mágicos"));
}

#[test]
fn codigo_limpo_sem_plano() {
    let a = analisar("fn somar(a: i32, b: i32) -> i32 {\n    a + b\n}\n");
    assert_eq!(a.plano.len(), 0);
    assert_eq!(a.complexidade_total, 1);
}

#[test]
fn magicos_ignoram_tipo_e_string() {
    let a = analisar("fn f(x: i32) -> i32 {\n    println!(\"versao 99\");\n    x + 42\n}\n");
    assert_eq!(a.numeros_magicos, 1);
}

#[test]
fn aplicar_seguro_apara_e_colapsa() {
    let (novo, alteradas) = aplicar_seguro("x = 1   \n\n\n\ny = 2");
    assert_eq!(novo, "x = 1\n\ny = 2\n");
    assert!(alteradas >= 2);
}

#[test]
fn aplicar_seguro_tabs_iniciais() {
    let (novo, _) = aplicar_seguro("\tx = 1\n");
    assert_eq!(novo, "    x = 1\n");
}

#[test]
fn json_e_extracao() {
    let json = analise_json(&demo());
    assert!(json.contains("\"complexidade_total\":15"));
    let codigo = extrair_codigo_json("{\"codigo\":\"fn f() {\\n  1\\n}\"}").unwrap();
    assert_eq!(codigo, "fn f() {\n  1\n}");
}

#[test]
fn grafico_deterministico() {
    assert_eq!(grafico_svg(&demo()), grafico_svg(&demo()));
    assert!(grafico_svg(&demo()).contains("6 passos numerados"));
}

#[test]
fn funcao_longa_gera_passo() {
    let mut codigo = String::from("fn grande() {\n");
    for i in 0..35 {
        codigo.push_str(&format!("    let v{i} = {i};\n"));
    }
    codigo.push_str("}\n");
    let a = analisar(&codigo);
    assert!(a.plano.iter().any(|p| p.titulo.contains("Extrair trechos")));
}
