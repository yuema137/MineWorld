# Per facts file: conversations reconstructed from spoke facts with the pack's rule (gap 300 s, unordered pair).
BEGIN{FS="\t"; gap=300}
$3=="spoke"{
  n=split($5,kv,"|"); sp="";li="";
  for(i=1;i<=n;i++){eq=index(kv[i],"="); k=substr(kv[i],1,eq-1); v=substr(kv[i],eq+1);
    if(k=="speaker")sp=v; if(k=="listener")li=v}
  if(sp==""||li=="") next
  t=$2+0; pair=(sp<li)?sp"-"li:li"-"sp;
  if((pair in last) && t-last[pair]<=gap){lines[pair]++}else{
    if(pair in last) close_one(pair)
    first[pair]=t; lines[pair]=1}
  last[pair]=t
}
function close_one(q,  d){ d=last[q]-first[q]; conv++; if(d>maxd){maxd=d; maxl_at=lines[q]} if(lines[q]>maxl)maxl=lines[q];
  if(d>=2700)n45++; if(d>=1800)n30++; if(d>=600)n10++ }
END{for(q in last) close_one(q); printf "%d\t%.1f\t%d\t%d\t%d\t%d\n", conv, maxd/60, maxl, n10, n30, n45}
