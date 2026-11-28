def mv(M,v): return [sum(M[i][j]*v[j] for j in range(3)) for i in range(3)]
def inv(m):
    a,b,c=m[0];d,e,f=m[1];g,h,i=m[2]
    A=e*i-f*h;Bv=-(d*i-f*g);C=d*h-e*g;det=a*A+b*Bv+c*C
    return [[A/det,-(b*i-c*h)/det,(b*f-c*e)/det],[Bv/det,(a*i-c*g)/det,-(a*f-c*d)/det],[C/det,-(a*h-b*g)/det,(a*e-b*d)/det]]
B=[[0.8951,0.2664,-0.1614],[-0.7502,1.7135,0.0367],[0.0389,-0.0685,1.0296]];Bi=inv(B)
def adapt(x,ws,wd):
    s=mv(B,ws);d=mv(B,wd);c=mv(B,x);return mv(Bi,[c[k]*d[k]/s[k] for k in range(3)])
def lab_xyz(L,a,b,w):
    g=lambda x: x**3 if x>=6/29 else 108/841*(x-4/29)
    M=(L+16)/116; return [w[0]*g(M+a/500),w[1]*g(M),w[2]*g(M-b/200)]
F=[[3.134136,-1.617036,-0.490662],[-0.978755,1.916142,0.033454],[0.07195,-0.228988,1.405386]]
enc=lambda v: 12.92*v if v<=0.0031308 else 1.055*v**(1/2.4)-0.055
D65=[0.9505,1,1.089]; D50=[0.9642,1,0.8249]
for lab in [(50,40,-40),(60,-30,30)]:
    for name,w in (('D65',D65),('D50',D50)):
        rgb=mv(F,adapt(lab_xyz(*lab,w),w,D50)); print(lab,name,[round(min(max(enc(c),0),1)*255) for c in rgb])
