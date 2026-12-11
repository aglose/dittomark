import os
import json,subprocess,os,sys
G=os.path.join(os.environ.get('GL_REPO', os.getcwd()), 'target/release/greenlight')
C=os.path.expanduser('~/scratch/detekt-custom-corpus')
D=os.environ.get('GL_DIFF_DIR', os.path.join(os.getcwd(), 'diff2'))
out=[]
for repo in sorted(os.listdir(C)):
    p=f'{C}/{repo}/SOURCE.txt'
    if not os.path.exists(p): continue
    dirs=open(p).readline().rstrip('\n').split('\t')[3].split()
    args=[G,'rules','--sources','--json']
    for d in dirs: args+=['--rule-sources',d]
    r=subprocess.run(args,cwd=f'{C}/{repo}',capture_output=True,text=True)
    try: rules=json.loads(r.stdout)
    except Exception as e:
        print('ERR',repo,r.stderr[:200],file=sys.stderr); continue
    for x in rules:
        if x['blocker'] is None:
            out.append(dict(repo=repo,source=x['source'],set=x['set'],id=x['id'],api=x['api'],cls=x['class'],file=x['file'],status=x['status']))
json.dump(out,open(D+'/admitted.json','w'),indent=1)
from collections import Counter
c=Counter((x['repo'],x['source'],x['api']) for x in out)
for k,v in sorted(c.items()): print(k,v)
print(len(out))
