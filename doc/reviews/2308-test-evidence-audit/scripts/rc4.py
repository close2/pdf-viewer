def rc4(key,n):
    S=list(range(256));j=0
    for i in range(256): j=(j+S[i]+key[i%len(key)])%256; S[i],S[j]=S[j],S[i]
    i=j=0;o=[]
    for _ in range(n):
        i=(i+1)%256;j=(j+S[i])%256;S[i],S[j]=S[j],S[i];o.append(S[(S[i]+S[j])%256])
    return bytes(o)
print(rc4([1,2,3,4,5],16).hex(' '))
