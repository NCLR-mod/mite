from pathlib import Path
import hashlib,json,zipfile,sys
p=Path(__file__).resolve().parents[1]
b=Path(sys.argv[1])/'wasm32-unknown-unknown/horizon-wasm'
compiler='1.99.1 58cf8f9c35b355199727627d07ae34a4e2846d67'
def leb(i):
    x=bytearray()
    while i>=128:
        x.append((i&127)|128);i>>=7
    x.append(i);return bytes(x)
def sha(x):return hashlib.sha512(x).hexdigest()
w=(p/'relinked.wasm').read_bytes()
assert w[:8]==b'\0asm\1\0\0\0' and b'dylink.0' in w and b'horizon.build' not in w
meta=json.dumps(dict(codegen_units=1,compiler=compiler,dependency_rlibs={},flags='-Crelocation-model=pic -Zshare-generics=n -Zdefault-visibility=hidden --cfg=horizon_shared_artifacts_v3',member_visibility='protected',panic='abort',profile='horizon-wasm',rlib=sha((b/'libmite.rlib').read_bytes()),target='wasm32-unknown-unknown'),separators=(',',':'),sort_keys=True).encode()
payload=leb(len(b'horizon.build'))+b'horizon.build'+meta
w+=b'\0'+leb(len(payload))+payload
manifest=(p/'horizon-mod.toml').read_text().strip()+f'\n\n[wasm]\nsha512 = "{sha(w)}"\ntoolchain = "{compiler}"\n'
out=p/'output'; out.mkdir(exist_ok=True)
with zipfile.ZipFile(out/'贝爷生存.hmod','w',zipfile.ZIP_DEFLATED,compresslevel=9) as z:
    z.writestr('horizon-mod.toml',manifest)
    z.writestr('mod.wasm',w)
    z.writestr('Cargo.toml',(p/'Cargo.toml').read_text().replace('../buildenv/horizon/','.horizon/sdk/api/'))
    for x in [p/'Cargo.lock',p/'README.zh.md',p/'LICENSE',p/'icon.png',*(p/'src').glob('*.rs')]:
        z.write(x,x.relative_to(p))
    for x in sorted((p/'pack').rglob('*')):
        if x.is_file():z.write(x,x.relative_to(p/'pack'))
