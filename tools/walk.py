import zlib,struct
W=25
def mirror(h): return h+h[-2::-1]
head=[mirror(r) for r in """\
......#......
......##.....
.......##....
........#####
........#####
.........#.##
.........####
........#####
......#.#####
....####..###
..###########
.############""".split("\n")]
torso="""\
.....########
.....###....#
......#######
......##...##
.......######
.......######""".split("\n")
arm=["####.","####.",".##..",".###.",".###.","####.",".##.."]
arm_fwd=["####.","####.",".##..",".###.","####.",".##..","....."]
def upper(lfwd,rfwd):
    rows=list(head)
    la=arm_fwd if lfwd else arm; ra=arm_fwd if rfwd else arm
    for i in range(7):
        t=mirror(torso[i]) if i<len(torso) else '.'*W
        l=la[i]; r=ra[i][::-1]
        rows.append(''.join(l[j] if j<5 and l[j]=='#' else r[j-20] if j>=20 and r[j-20]=='#' else t[j] for j in range(W)))
    return rows  # 18 rows
neutral_legs="""\
.......####...####.......
.......###.....###.......
.......###.....###.......
......####.....####......""".split("\n")
stepL="""\
.......####...####.......
.......####...####.......
.......###.....###.......
......####.....###.......
...............####......""".split("\n")
stepR=[r[::-1] for r in stepL]
H=23
blank=['.'*W]
f_neutral=blank+upper(0,0)[:18]+neutral_legs
# upper is 18 rows but rows 17 (arm tail) overlaps leg row; merge
def frame(up,legs,dy):
    g=[list('.'*W) for _ in range(H)]
    for y,r in enumerate(up):
        for x,c in enumerate(r):
            if c=='#' and 0<=y+dy<H: g[y+dy][x]='#'
    for i,r in enumerate(legs):
        y=H-len(legs)+i
        for x,c in enumerate(r):
            if c=='#': g[y][x]='#'
    return [''.join(r) for r in g]
frames=[frame(upper(0,0),neutral_legs,1),frame(upper(0,1),stepL,0),
        frame(upper(0,0),neutral_legs,1),frame(upper(1,0),stepR,0)]
FG=(192,192,192);BG=(34,34,34)
def png(name,grid,S,transparent=False):
    on=bytes(FG)+(b'\xff' if transparent else b''); off=bytes(BG)+b'\0' if transparent else bytes(BG)
    Hh=len(grid);Ww=len(grid[0]);raw=b''
    for y in range(Hh*S):
        raw+=b'\0'+b''.join((on if grid[y//S][x//S]=='#' else off) for x in range(Ww*S))
    ch=lambda t,d:struct.pack('>I',len(d))+t+d+struct.pack('>I',zlib.crc32(t+d))
    open(name,'wb').write(b'\x89PNG\r\n\x1a\n'+ch(b'IHDR',struct.pack('>IIBBBBB',Ww*S,Hh*S,8,6 if transparent else 2,0,0,0))+ch(b'IDAT',zlib.compress(raw,9))+ch(b'IEND',b''))
pad=2
def padg(g): return ['.'*(W+2*pad)]*pad+['.'*pad+r+'.'*pad for r in g]+['.'*(W+2*pad)]*pad
sheet=[''.join(f[y] for f in frames) for y in range(H)]
import os; A=os.path.join(os.path.dirname(os.path.abspath(__file__)),'..','assets'); png(os.path.join(A,'minotaur_walk.png'),sheet,1,transparent=True)
png(os.path.join(A,'preview','minotaur_walk_12x.png'),[''.join(padg(f)[y] for f in frames) for y in range(H+2*pad)],12)
def lzw(px,mcs=2):
    clear=1<<mcs;eoi=clear+1;out=[];
    def reset(): return {bytes([i]):i for i in range(clear)},eoi+1,mcs+1
    d,nxt,cs=reset();out.append((clear,cs));w=b''
    for p in px:
        wc=w+bytes([p])
        if wc in d: w=wc;continue
        out.append((d[w],cs));
        if nxt<4096: d[wc]=nxt;nxt+=1
        if nxt>(1<<cs) and cs<12: cs+=1
        if nxt>=4095: out.append((clear,cs));d,nxt,cs=reset()
        w=bytes([p])
    out.append((d[w],cs));out.append((eoi,cs))
    acc=0;bits=0;b=bytearray()
    for c,s in out:
        acc|=c<<bits;bits+=s
        while bits>=8: b.append(acc&255);acc>>=8;bits-=8
    if bits: b.append(acc&255)
    return bytes([mcs])+b''.join(bytes([len(b[i:i+255])])+b[i:i+255] for i in range(0,len(b),255))+b'\0'
def gif(name,frames,S,delay_cs):
    gw=(W+2*pad)*S;gh=(H+2*pad)*S
    o=b'GIF89a'+struct.pack('<HHBBB',gw,gh,0b10000001,0,0)+bytes(BG+FG+(0,0,0)+(0,0,0))
    o+=b'\x21\xff\x0bNETSCAPE2.0\x03\x01\0\0\0'
    for f in frames:
        g=padg(f);px=bytes(1 if g[y//S][x//S]=='#' else 0 for y in range(gh) for x in range(gw))
        o+=b'\x21\xf9\x04\x04'+struct.pack('<H',delay_cs)+b'\0\0'
        o+=b'\x2c'+struct.pack('<HHHHB',0,0,gw,gh,0)+lzw(px)
    open(name,'wb').write(o+b'\x3b')
gif(os.path.join(A,'preview','minotaur_walk.gif'),frames,12,18)
