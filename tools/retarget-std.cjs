const fs=require('node:fs'), assert=require('node:assert/strict');
const std = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const guest = new WebAssembly.Module(fs.readFileSync(process.argv[3]));
const stdExports=WebAssembly.Module.exports(std), own=new Set(WebAssembly.Module.exports(guest).map(x=>x.name));
const symbols=new Set(stdExports.map(x=>x.name));
const norm=s=>s.replace(/Cs[A-Za-z0-9]+_/g,'CsX_').replace(/marker4(?:Send|Sync)NtB[A-Za-z0-9]+_4(?:Send|Sync)/g,'marker4Auto');
const changes=[];
for(const x of WebAssembly.Module.imports(guest)){
  if(x.module==='horizon'||own.has(x.name)||symbols.has(x.name)||x.name.startsWith('__')||x.name==='memory')continue;
  assert(['env','GOT.mem','GOT.func'].includes(x.module));
  const kind=x.module==='GOT.mem'?'global':'function';
  const matches=stdExports.filter(y=>y.kind===kind&&norm(y.name)===norm(x.name));
  assert.equal(matches.length,1,x.name);
  changes.push([x.module,x.name,matches[0].name]);
}
console.log(JSON.stringify(changes));
