import json,sys,subprocess
from pathlib import Path
std, source, out=sys.argv[1:]
fixes={(m,k):v for m,k,v in json.loads(subprocess.check_output(['node','retarget-std.cjs',std,source]))}
b=Path(source).read_bytes()
i=8
def n():
 global i
 v=s=0
 while True:
  x=b[i]; i+=1; v|=(x&127)<<s; s+=7
  if not x&128:return v
def take(k):
 global i
 value=b[i:i+k];i+=k;return value
def name():return take(n()).decode()
def leb(k):
 a=bytearray()
 while k>=128:
  a.append((k&127)|128);k>>=7
 a.append(k)
 return bytes(a)
def nm(s):
 u=s.encode();return leb(len(u))+u
def limits():
 f=n();n()
 if f&1:n()
result=bytearray(b[:8]); changed=0
while i<len(b):
 start=i; sec=take(1)[0]; size=n(); end=i+size
 if sec==2:
  count=n(); body=bytearray(leb(count))
  for _ in range(count):
   mod,key=name(),name(); at=i; tag=take(1)[0]
   if tag==0:n()
   elif tag==1:take(1);limits()
   elif tag==2:limits()
   elif tag==3:take(2)
   elif tag==4:take(1);n()
   else:raise ValueError(tag)
   replacement=fixes.get((mod,key),key)
   body.extend(nm(mod)+nm(replacement)+b[at:i])
   changed+=replacement!=key
  assert i==end
  result.extend(b'\2'+leb(len(body))+body)
 else:
  result.extend(b[start:end]);i=end
assert changed==len(fixes)
Path(out).write_bytes(result)
print(f'Relinked {changed} standard-library symbol names to the stock NCLR library.')
