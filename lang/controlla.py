import sys,os
d=os.path.dirname(os.path.abspath(__file__)); it=open(d+'/it.txt',encoding='utf8').read().split('\n')[:-1]
ok=True
for c in sys.argv[1:]:
    try: x=open(f'{d}/{c}.txt',encoding='utf8').read().rstrip('\n').split('\n')
    except Exception as e: print(c,'manca'); ok=False; continue
    e=[]
    if len(x)!=len(it): e.append(f'righe {len(x)} invece di {len(it)}')
    for n,(a,b) in enumerate(zip(it,x),1):
        if not b.strip(): e.append(f'{n}: vuota ({a})')
        elif a.count('{')!=b.count('{'): e.append(f'{n}: segnaposto: {a} / {b}')
    same=sum(a==b for a,b in zip(it,x))
    print(c,'OK' if not e else e[:8],'uguali all\'italiano:',same); ok&=not e
sys.exit(not ok)
