#!/usr/bin/env python3
"""Prints reference answers for core/tests/number_types.rs, from the Python port of libphonenumber (pip install
phonenumbers==9.0.44): scripts/number_types_reference.py SEED COUNT > core/tests/data/number_types.tsv"""
import phonenumbers as p,random,sys
random.seed(int(sys.argv[1])); n=int(sys.argv[2])
T={v:k for k,v in vars(p.PhoneNumberType).items() if isinstance(v,int)}
regs=sorted(p.SUPPORTED_REGIONS)
def ref(s,r):
    try: x=p.parse(s,r)
    except p.NumberParseException: return 'ERR'
    reg=p.region_code_for_number(x) or 'None'; t=T[p.number_type(x)]
    return f'{reg}:{t}:{p.format_number(x,0)}' if t!='UNKNOWN' else 'UNKNOWN'
for i in range(n):
    r=random.choice(regs); k=random.random()
    ex=p.example_number_for_type(r,random.choice([0,1,2,3,4,6,7,8,9,10])) or p.example_number(r)
    if ex is None: continue
    d=list(p.national_significant_number(ex))
    for _ in range(random.choice([0,0,1,2,4])): d[random.randrange(len(d))]=str(random.randrange(10))
    if random.random()<.1: d=d[:-1]
    if random.random()<.1: d.append(str(random.randrange(10)))
    d=''.join(d)
    f=random.randrange(6)
    if f==0: s='+%d%s'%(ex.country_code,d)
    elif f==1: s=d
    elif f==2: s='00%d%s'%(ex.country_code,d)
    elif f==3: s=(p.ndd_prefix_for_region(r,True) or '')+d
    elif f==4: s='%d%s'%(ex.country_code,d)
    else: s='+%d %s-%s'%(ex.country_code,d[:3],d[3:])
    home=r if random.random()<.8 else random.choice(regs)
    print(s,home,ref(s,home),sep='\t')
