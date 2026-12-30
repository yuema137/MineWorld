import sys
p,a,b=sys.argv[1:4]; a=a.encode().decode("unicode_escape"); b=b.encode().decode("unicode_escape")
t=open(p).read(); assert t.count(a)==1,t.count(a); open(p,"w").write(t.replace(a,b))
