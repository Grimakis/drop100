"""Each mockup compiles to a stock mode-zero stream and an independent pixel target."""
import crt
from pathlib import Path

ESC = b'\x1b'
def pos(y,x):
    return ESC+b'Y'+bytes([32+y,32+x])

def layout(kind):
    screen = [[(32,False)]*80 for _ in range(25)]
    def put(y,x,s,rev=False):
        if isinstance(s,str):
            s=s.encode('ascii')
        assert 0<=x and x+len(s)<=80
        screen[y][x:x+len(s)] = [(c,rev) for c in s]
    def bar(y,x,w,title):
        put(y,x,(' '+title).ljust(w),True)
    def rail(y,x,w):
        put(y,x,b'\xf1'*w)
    def box(y,x,w,h):
        put(y,x,b'\xf0'+b'\xf1'*w+b'\xf2')
        put(y+h+1,x,b'\xf6'+b'\xf1'*w+b'\xf7')
        for j in range(1,h+1):
            for i in [0,w+1]:
                put(y+j,x+i,b'\xf5')
    patterns = [b'  ',b'\xef\xef',b'\xff\xff',b'[]',b'\xe5\xe6']
    if kind=='dock':
        left,step,info,keys = 28,2,4,57
        bar(0,2,76,'DROP100     /     CENTRAL FREIGHT                  NIGHT SHIFT     04:20')
        put(23,27,b'\xfc\xfb'*13)
        put(24,4,'RUN  014')
        put(24,29,'CLEAR A ROW TO DISPATCH')
        put(24,62,'SPEAKER  ON')
    elif kind=='wide':
        left,step,info,keys = 22,3,2,61
        patterns=[b'   ',b'   ',b'###',b'[X]',b'/ /']
        put(0,32,'D R O P  1 0 0')
        rail(1,1,78)
        rail(23,1,78)
        put(24,31,'BAY 07  /  LOADING')
    else:
        left,step,info,keys = 7,2,39,60
        patterns = [b'  ',b'<>',b'::',b'[]',b'##']
        bar(1,4,29,'07            FREIGHT LIFT')
        put(1,39,'D R O P  1 0 0     /     DISPATCH')
        rail(2,39,38)
        rail(22,39,38)
        put(23,39,'MANIFEST 014          SHIFT IN PROGRESS')
    box(2,left-1,12*step,19)
    if kind=='dock':
        put(2,29,'//  LOADING BAY 07  //',True)
    for y in range(3,22):
        if (22-y)%5==0:
            put(y,left-4,'%02d'%(22-y))
            put(y,left+12*step+1,'-')
    for y,label,val in [(4,'SCORE','018450'),(7,'RECORD','031600'),(11,'SHIPMENTS','024'),(14,'LEVEL','04'),(17,'CHAIN','x03')]:
        put(y,info,label)
        put(y+1,info+8,val)
    rail(10,info,16)
    bar(20,info,16,'IN TRANSIT')
    bar(4,keys,16,'NEXT  /  LOT 15')
    for y,x in [(6,0),(6,1),(7,1),(7,2)]:
        put(y,keys+4+2*x,b'\xff\xff' if kind=='dock' else b'[]')
    rail(9,keys,16)
    for y,t in enumerate(['LEFT/RT   SHIFT','Z / X     TURN','DOWN      LOWER','SPACE     DROP','','P         PAUSE','S         SOUND','Q         QUIT']):
        put(11+y,keys,t)
    pile=['000000000002','030000001022','033000041122','123400044332','123442224331','111332022111']
    for y,row in enumerate(pile):
        for x,c in enumerate(row):
            if c!='0':
                put(16+y,left+x*step,patterns[int(c)],kind=='wide' and c=='1')
    if kind!='dock':
        for x,y in [(4,4),(4,5),(5,5),(6,5),(6,6)]:
            put(3+y,left+step*x,patterns[1],kind=='wide')
    return screen

def compile_screen(screen):
    data=bytearray()
    reverse=False
    for y,row in enumerate(screen):
        end=0
        for x,(c,inv) in enumerate(row):
            if (c,inv)==(32,False):
                continue
            if not end or x>end+3:
                data.extend(pos(y,x))
            elif x>end:
                if reverse:
                    data.extend(ESC+b'q')
                    reverse=False
                data.extend(b' '*(x-end))
            if inv!=reverse:
                data.extend(ESC+(b'p' if inv else b'q'))
                reverse=inv
            data.append(c)
            end=x+1
    return bytes(data)+(ESC+b'q' if reverse else b'')

def raster(screen):
    buf=bytearray(640*200)
    for y,row in enumerate(screen):
        for x,(c,rev) in enumerate(row):
            crt.glyph(buf,640,x*8,y*8,c,rev)
    return buf

def frame(n):
    # Five-unit offset pallet, rotated about the center crate.
    cells=[(-1,-1),(-1,0),(0,0),(1,0),(1,1)]
    for _ in range((n//5)%4):
        cells=[(-y,x) for x,y in cells]
    return [(x+2+abs((n-n//5)%14-7),y+1+abs((n//3+10)%20-10)) for x,y in cells]

def preview(kind,n=3):
    screen=layout(kind)
    if kind=='dock':
        for x,y in frame(n):
            screen[y+3][28+2*x:30+2*x]=[(239,False)]*2
    return raster(screen)

if __name__=='__main__':
    import sys
    crt.load(sys.argv[1])
    for kind in ('dock','wide','manifest'):
        crt.png('docs/'+kind+'.png',preview(kind),640,1280,960)
