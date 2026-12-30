"""Recognises decorations of programs and page mock-ups."""
import numpy as np

from .letters import parts


def _array(image, side=1000):
    im=image.convert('RGB'); k=side/max(im.size)
    if k<1 or k>1.3: im=im.resize([max(8,round(v*min(k,3))) for v in im.size], 4 if k<1 else 3)
    return np.asarray(im).astype(np.int16)


def window_buttons(image):
    a=_array(image); h,w=a.shape[:2]
    a=a[:max(40,round(.12*h)),:round(.2*w)]
    r,g,b=a[...,0],a[...,1],a[...,2]
    found=[]
    for mask in ((r>=190)&(g<=130)&(b<=130), (r>=190)&(g>=140)&(b<=110), (g>=150)&(r<=130)&(b<=140)):
        (top,foot,left,right,area),_=parts(mask)
        W,H=right-left,foot-top
        ok=(W>=7)&(W<=34)&(abs(W-H)<=2)&(area>=.65*W*H)&(area<=.92*W*H)
        found.append([(int(top[i]),int(left[i]),int(W[i])) for i in np.flatnonzero(ok)])
    for t,l,s in found[0]:
        for t2,l2,s2 in found[1]:
            if abs(t-t2)<=2 and abs(s-s2)<=2 and s<l2-l<=3*s:
                for t3,l3,s3 in found[2]:
                    if abs(t-t3)<=2 and abs(s-s3)<=2 and abs((l3-l2)-(l2-l))<=3: return True
    return False


def hinted_lines(image):
    a=_array(image); h,w=a.shape[:2]
    code=(a[...,0]>>3).astype(np.int32)<<10|(a[...,1]>>3)<<5|a[...,2]>>3
    n=np.bincount(code.ravel(),minlength=1<<15)
    best=0
    for v in np.argsort(n)[::-1][:6]:
        if n[v]<.01*h*w: break
        colour=a[code==v].mean(0)
        mask=np.abs(a-colour.round().astype(np.int16)).max(-1)<=5
        (top,foot,left,right,area),_=parts(mask)
        W,H=right-left,foot-top
        T=area/np.maximum(W,1)
        ok=np.flatnonzero((T>=4)&(T<=max(6,.045*h))&(W>=6*T)&(W<=.6*w)&(H<=1.15*T+.03*W+1))
        keep=[]
        for i in ok:
            t,f,l,r=top[i],foot[i],left[i],right[i]
            if t<3 or f>h-4: continue
            around=np.concatenate([a[t-3,l+2:r-2],a[f+2,l+2:r-2]])
            ground=np.median(around,0)
            d=np.abs(colour-ground).max()
            if 8<=d<=80 and max(colour)-min(colour)<=30 and (np.abs(around-ground).max(-1)<=8).mean()>=.95: keep.append((int(round(T[i])),int(W[i])))
        if keep:
            hs=np.median([k[0] for k in keep]); keep=[k for k in keep if abs(k[0]-hs)<=2]
            if len({k[1]//8 for k in keep})>=3: best=max(best,len(keep))
    return best
