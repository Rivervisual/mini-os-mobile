import base64,sys
sys.path.insert(0,__file__.rsplit('\\',1)[0]); from phone import run
data=base64.b64encode(open(sys.argv[1],'rb').read()).decode()
dst=sys.argv[2]; run(f"rm -f {dst}.b64")
for i in range(0,len(data),700):
    run(f"printf %s '{data[i:i+700]}' >> {dst}.b64",20)
print(run(f"base64 -d {dst}.b64 > {dst} && chmod 755 {dst} && sha256sum {dst}"))
import hashlib; print(hashlib.sha256(open(sys.argv[1],'rb').read()).hexdigest())
