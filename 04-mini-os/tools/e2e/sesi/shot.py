import sys,base64,gzip,re
from phone import run
from PIL import Image
o=run('sh /tmp/shot.sh '+sys.argv[2],60)
b=''.join(l.strip() for l in o.splitlines() if re.fullmatch(r'[A-Za-z0-9+/=]{4,}',l.strip()))
raw=gzip.decompress(base64.b64decode(b))
Image.frombytes('RGBA',(720,1280),raw).convert('RGB').resize((360,640)).save(sys.argv[1])
print('ok')
