// SPDX-License-Identifier: Apache-2.0
//! Pagină HTML unică, offline, pentru verificarea semnăturii PECETE direct în browser.
//! Fără rețea: CSP `default-src 'none'`, fără fetch/XMLHttpRequest/adrese externe.

pub fn verifier_html() -> String {
    PAGE.to_string()
}

const PAGE: &str = r##"<!DOCTYPE html>
<html lang="ro">
<head>
<meta charset="utf-8">
<meta http-equiv="Content-Security-Policy" content="default-src 'none'; script-src 'unsafe-inline'; style-src 'unsafe-inline'; img-src data:">
<meta name="viewport" content="width=device-width, initial-scale=1">
<title>PECETE - verificator offline</title>
<style>
body{font:16px/1.5 system-ui,sans-serif;max-width:50rem;margin:1.5rem auto;padding:0 1rem;color:#1b1b1b;background:#fafafa}
h1{font-size:1.5rem}
textarea{width:100%;box-sizing:border-box;font:13px monospace;min-height:5rem}
label{display:block;margin-top:1rem;font-weight:600}
#drop{border:2px dashed #666;border-radius:8px;padding:1.5rem;text-align:center;margin-top:1rem;background:#fff}
#drop.over{background:#e8f0ff}
button{margin-top:1rem;padding:.6rem 1.2rem;font-size:1rem}
table{border-collapse:collapse;width:100%;margin-top:1rem}
td,th{border:1px solid #bbb;padding:.3rem .5rem;text-align:left;word-break:break-all}
.OK{color:#0a6b1f;font-weight:700}.MODIFICAT{color:#b00020;font-weight:700}.LIPSA{color:#8a5a00;font-weight:700}.NELISTAT{color:#555;font-weight:700}
#sig{margin-top:1rem;font-weight:700}
.note{background:#fff8e1;border:1px solid #e0c060;padding:.7rem;border-radius:6px;margin-top:1rem;font-size:.95rem}
</style>
</head>
<body>
<h1>PECETE - verificator offline</h1>
<p>Totul se întâmplă local, în acest browser. Nu se trimite nimic nicăieri.</p>
<div class="note"><b>Ce dovedește și ce nu.</b> Verificarea arată că fișierele se potrivesc cu lista semnată <i>de cheia publică pe care ați furnizat-o aici</i>, adică integritatea lor. Nu dovedește cine este editorul: dacă cheia publică vine din aceeași sursă ca fișierele, un atacator le poate înlocui pe toate. Obțineți cheia pe un canal separat și de încredere. Rezultatul nu spune nimic despre SmartScreen, Gatekeeper sau alte avertismente ale sistemului de operare.</div>
<div id="drop">Trageți aici SHA256SUMS, SHA256SUMS.sig, cheia publică (.pub / .pem) și fișierele descărcate</div>
<p><input type="file" id="pick" multiple></p>
<label for="sums">SHA256SUMS</label><textarea id="sums" spellcheck="false"></textarea>
<label for="sigin">SHA256SUMS.sig (base64, Ed25519)</label><textarea id="sigin" spellcheck="false"></textarea>
<label for="pem">Cheie publică (PEM, SPKI)</label><textarea id="pem" spellcheck="false" placeholder="-----BEGIN PUBLIC KEY-----"></textarea>
<div id="filesinfo">Fișiere încărcate: 0</div>
<button id="go" type="button">Verifică</button>
<div id="sig" role="status"></div>
<div id="err" role="alert"></div>
<table id="tbl" hidden><thead><tr><th>Stare</th><th>Fișier</th></tr></thead><tbody id="rows"></tbody></table>
<script>
(function(){
"use strict";
var files=[];
function $(i){return document.getElementById(i);}
function b64bytes(s){
  s=String(s).replace(/\s+/g,"").replace(/-/g,"+").replace(/_/g,"/");
  while(s.length%4)s+="=";
  var bin=atob(s),o=new Uint8Array(bin.length);
  for(var i=0;i<bin.length;i++)o[i]=bin.charCodeAt(i);
  return o;
}
function pemToDer(pem){
  var m=/-----BEGIN PUBLIC KEY-----([\s\S]*?)-----END PUBLIC KEY-----/.exec(pem);
  if(!m)throw new Error("Cheia publică trebuie să fie PEM de tip PUBLIC KEY (SPKI).");
  return b64bytes(m[1]);
}
function hex(buf){
  var a=new Uint8Array(buf),s="";
  for(var i=0;i<a.length;i++)s+=(a[i]<16?"0":"")+a[i].toString(16);
  return s;
}
function parseSums(t){
  var out=[],lines=String(t).split(/\r?\n/);
  for(var i=0;i<lines.length;i++){
    var m=/^([0-9a-fA-F]{64}) [ *](.+)$/.exec(lines[i]);
    if(m)out.push({hash:m[1].toLowerCase(),name:m[2]});
  }
  return out;
}
function baseName(n){return String(n).split(/[\\\/]/).pop();}
async function verifySig(sumsText,sigB64,pem){
  var subtle=globalThis.crypto&&globalThis.crypto.subtle;
  if(!subtle)throw new Error("BROWSER_VECHI");
  var key;
  try{
    key=await subtle.importKey("spki",pemToDer(pem),{name:"Ed25519"},false,["verify"]);
  }catch(e){
    if(e&&e.name==="NotSupportedError")throw new Error("BROWSER_VECHI");
    throw new Error("Cheia publică nu a putut fi citită: "+(e&&e.message?e.message:e));
  }
  var sig=b64bytes(sigB64);
  return await subtle.verify({name:"Ed25519"},key,sig,new TextEncoder().encode(sumsText));
}
async function runAll(sumsText,sigB64,pem,fl){
  var res={sigOk:false,rows:[]};
  res.sigOk=await verifySig(sumsText,sigB64,pem);
  var entries=parseSums(sumsText),byName={};
  for(var i=0;i<fl.length;i++)byName[baseName(fl[i].name)]=fl[i];
  var listed={};
  for(var j=0;j<entries.length;j++){
    var e=entries[j];listed[e.name]=1;
    var f=byName[e.name];
    if(!f){res.rows.push({status:"LIPSA",name:e.name});continue;}
    var h=hex(await crypto.subtle.digest("SHA-256",await f.arrayBuffer()));
    res.rows.push({status:h===e.hash?"OK":"MODIFICAT",name:e.name});
  }
  for(var k in byName)if(!listed[k])res.rows.push({status:"NELISTAT",name:k});
  return res;
}
function ui(){
  var drop=$("drop");
  function readText(f){return f.text();}
  async function take(list){
    for(var i=0;i<list.length;i++){
      var f=list[i],n=baseName(f.name);
      if(n==="SHA256SUMS")$("sums").value=await readText(f);
      else if(n==="SHA256SUMS.sig")$("sigin").value=(await readText(f)).trim();
      else if(/\.(pub|pem)$/i.test(n))$("pem").value=await readText(f);
      else files.push(f);
    }
    $("filesinfo").textContent="Fișiere încărcate: "+files.length;
  }
  drop.addEventListener("dragover",function(e){e.preventDefault();drop.className="over";});
  drop.addEventListener("dragleave",function(){drop.className="";});
  drop.addEventListener("drop",function(e){e.preventDefault();drop.className="";take(e.dataTransfer.files);});
  $("pick").addEventListener("change",function(e){take(e.target.files);});
  $("go").addEventListener("click",async function(){
    var sg=$("sig"),er=$("err"),tb=$("rows");
    sg.textContent="";er.textContent="";tb.textContent="";$("tbl").hidden=true;
    try{
      var r=await runAll($("sums").value,$("sigin").value,$("pem").value,files);
      sg.textContent=r.sigOk
        ?"Semnătura listei este VALIDĂ pentru cheia furnizată (integritate; nu identitatea editorului)."
        :"Semnătura NU este validă pentru cheia furnizată. Nu vă bazați pe rezultatele de mai jos.";
      sg.className=r.sigOk?"OK":"MODIFICAT";
      r.rows.forEach(function(x){
        var tr=document.createElement("tr"),a=document.createElement("td"),b=document.createElement("td");
        a.textContent=x.status;a.className=x.status;b.textContent=x.name;
        tr.appendChild(a);tr.appendChild(b);tb.appendChild(tr);
      });
      $("tbl").hidden=false;
    }catch(e){
      er.textContent=(e&&e.message==="BROWSER_VECHI")
        ?"Browserul este prea vechi: nu suportă semnături Ed25519 în WebCrypto. Actualizați browserul (sau folosiți „pecete verify” din linia de comandă)."
        :"Eroare: "+(e&&e.message?e.message:e);
    }
  });
}
if(globalThis.__PECETE_TEST__){globalThis.__PECETE_TEST__.runAll=runAll;globalThis.__PECETE_TEST__.parseSums=parseSums;}
else ui();
})();
</script>
</body>
</html>
"##;
