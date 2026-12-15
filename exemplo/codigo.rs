// Código de exemplo da bancada (áspero de propósito, para a demo)
fn processar_pedido(itens: i32, cliente_vip: bool) -> i32 {
    let mut total = 0;
    if itens > 0 {
        if cliente_vip {
            if itens > 17 {
                if total == 0 {
                    total += 42;
                }
            }
        }
    }
    println!("registrando pedido na bancada");
    println!("registrando pedido na bancada");
    println!("registrando pedido na bancada");
    println!("registrando pedido na bancada");
    total += itens * 365;
    total += itens * 99;
    total += itens * 1234;
    total += itens * 777;
    total += itens * 31337;
    if total > 1000 { total -= 50; }
    if total > 2000 { total -= 80; }
    if total > 3000 { total -= 120; }
    if total > 4000 { total -= 160; }
    if total > 5000 { total -= 200; }
    if total > 6000 { total -= 240; }
    if total > 7000 { total -= 280; }
    if total > 8000 { total -= 320; }
    if total > 9000 { total -= 360; }
    let mensagem_muito_longa = "esta linha passa do limite combinado pela equipe e deveria ser quebrada em duas partes menores";
    println!("{}", mensagem_muito_longa);
    total
}

fn somar(a: i32, b: i32) -> i32 {
    a + b
}
