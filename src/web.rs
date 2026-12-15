//! Interface-objeto: bancada de marceneiro com peças lixadas numeradas.

pub const PAGINA: &str = r#"<!DOCTYPE html>
<html lang="pt-BR"><head><meta charset="utf-8">
<title>ARA 722 — Refatoração Assistida</title>
<style>
body{margin:0;font-family:Georgia,serif;color:#2e1c0e;background:#6e4a22;background-image:repeating-linear-gradient(0deg,#6e4a22 0 64px,#64431f 64px 67px)}
.bancada{max-width:1020px;margin:26px auto;background:linear-gradient(180deg,#b9824c,#a9743f);border:10px solid #54371a;border-radius:8px;box-shadow:0 20px 44px #000a;padding:26px 38px 30px;position:relative}
.bancada:before{content:"";position:absolute;left:0;right:0;top:0;height:14px;background:repeating-linear-gradient(90deg,#8a5a2e 0 118px,#7c5027 118px 122px)}
h1{margin:8px 0 2px;font-size:38px;letter-spacing:.5px}
.sub{font-style:italic;color:#4a2f14;margin-top:0}
.morsa{float:right;width:120px;height:86px;background:linear-gradient(180deg,#5a5f66,#34383e);border-radius:6px;position:relative;box-shadow:inset 0 -12px 0 #22262b}
.morsa:before{content:"";position:absolute;left:14px;right:14px;top:16px;height:26px;background:#e8c98f;border:2px solid #6e4a22}
.morsa:after{content:"";position:absolute;left:52px;bottom:-26px;width:14px;height:30px;background:#34383e;border-radius:4px}
textarea{width:100%;height:200px;box-sizing:border-box;background:#e8c98f;background-image:repeating-linear-gradient(0deg,transparent 0 26px,#d9b87866 26px 27px);border:3px solid #6e4a22;border-radius:4px;font-family:ui-monospace,monospace;font-size:14px;padding:12px;color:#2e1c0e}
button{background:#54371a;color:#f3e2c2;border:none;border-radius:4px;padding:11px 24px;font-family:Georgia,serif;font-size:17px;cursor:pointer;box-shadow:2px 3px 0 #0007}
.pecas{display:flex;flex-wrap:wrap;gap:14px;margin-top:18px}
.peca{background:#e8c98f;border:2px solid #6e4a22;border-radius:4px;padding:12px 16px 12px 52px;position:relative;flex:1 1 280px;box-shadow:3px 4px 0 #0005}
.peca .num{position:absolute;left:10px;top:10px;width:32px;height:32px;border-radius:50%;background:#54371a;color:#f3e2c2;text-align:center;line-height:32px;font-weight:bold}
.peca b{display:block}
.peca small{color:#5a3d1c}
.medidas{font-family:ui-monospace,monospace;background:#00000018;border-radius:4px;padding:10px 14px}
</style></head><body>
<div class="bancada">
<div class="morsa" title="morsa da bancada"></div>
<h1>Bancada de refatoração</h1>
<p class="sub">ARA 722 · Refatoração Assistida — peça áspera entra, passos numerados e verificados saem</p>
<textarea id="codigo">fn processar(itens: i32) -> i32 {
    let mut total = 0;
    if itens > 17 { total += 42; }
    println!("registrando");
    println!("registrando");
    println!("registrando");
    total
}</textarea>
<p><button onclick="medir()">Medir a peça</button></p>
<div class="medidas" id="medidas">medindo a peça da demo…</div>
<div class="pecas" id="pecas"></div>
</div>
<script>
function mostrar(r){
  document.getElementById('medidas').textContent =
    r.linhas+' linhas · '+r.funcoes.length+' funções · complexidade '+r.complexidade_total+
    ' · duplicadas '+r.duplicadas+' · números mágicos '+r.numeros_magicos+
    ' · profundidade '+r.profundidade_max;
  document.getElementById('pecas').innerHTML = r.plano.map(p =>
    '<div class="peca"><span class="num">'+p.ordem+'</span><b>'+p.titulo+'</b>'+p.motivo+
    '<br><small>risco '+p.risco+' · verificação: '+p.verificacao+'</small></div>').join('')
    || '<div class="peca"><span class="num">✓</span><b>Peça lisa</b>nenhum passo necessário.</div>';
}
async function medir(){
  const codigo=document.getElementById('codigo').value;
  const r=await fetch('/api/analisar',{method:'POST',headers:{'Content-Type':'application/json'},body:JSON.stringify({codigo})});
  mostrar(await r.json());
}
fetch('/api/demo').then(r=>r.json()).then(mostrar);
</script></body></html>
"#;
