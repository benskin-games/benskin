"""The market town, Mbouda. x goes east, z goes south, in metres. Every road is drawn by hand for the game."""
import math,sys
BROOK=[(800,-880),(738,-720),(790,-560),(762,-400),(850,-270),(838,-130),(890,30),(828,180),(772,330),(742,480),(805,620),(758,840)]
WEST=[(-940,-330),(-800,-338),(-690,-250),(-712,-110),(-668,20),(-712,160),(-668,300),(-600,420),(-632,560),(-560,690),(-610,840)]
RIVERS=[(BROOK,5),(WEST,2.4)]
SHORE=[]
ART={
'grande rue':(2,[(0,190),(0,80),(0,-40),(0,-150)]),
'route de Bafoussam':(2,[(928,322),(810,345),(690,300),(560,318),(430,378),(300,384),(180,340),(82,292),(22,244),(0,190)]),
'route de Bamenda':(2,[(0,-150),(-60,-262),(-170,-340),(-290,-390),(-380,-480),(-420,-600),(-510,-710),(-565,-812)]),
'route de Galim':(2,[(0,-150),(92,-240),(130,-360),(210,-470),(240,-600),(200,-710),(232,-812)]),
'rue du marche':(1,[(0,-150),(120,-142),(232,-85),(292,20),(268,150),(222,250),(180,340)]),
'route de louest':(1,[(0,190),(-110,235),(-240,222),(-370,270),(-500,250),(-620,300),(-760,280),(-878,330)]),
'route du vieux quartier':(1,[(0,-40),(-120,-20),(-230,-70),(-360,-38),(-480,-92),(-600,-50),(-740,-100),(-878,-70)]),
'route est':(1,[(232,-85),(370,-132),(500,-90),(640,-152),(780,-120),(928,-190)]),
'rue de la gare':(1,[(-290,-390),(-165,-485),(-10,-505),(100,-440),(130,-360)]),
'boucle nord':(1,[(210,-470),(360,-505),(470,-420),(512,-260),(500,-90)]),
'ceinture ouest':(1,[(-380,-480),(-505,-400),(-560,-250),(-600,-50),(-552,110),(-500,250),(-430,400),(-290,482),(-130,470)]),
'ceinture sud':(1,[(-130,470),(30,522),(190,498),(330,560),(480,505),(560,318)]),
'route du sud':(1,[(-110,235),(-88,350),(-130,470),(-205,600),(-160,758)]),
'traverse est':(1,[(430,378),(472,220),(448,60),(500,-90)]),
'piste du nord-ouest':(1,[(-420,-600),(-560,-558),(-700,-600),(-878,-560)]),
'piste des collines':(1,[(330,560),(415,680),(560,722),(690,680),(850,722)]),
'piste du nord-est':(1,[(640,-152),(690,-300),(655,-450),(550,-575),(400,-605),(240,-600)]),
}
STRAIGHT=('grande rue','grande rue du marche')
LIVES={'grande rue du marche':'trade'}
FILLS=3;STEP=18;MOST=540
Q=dict(
centre=('',(20,-10),(150,190),56,64,.08,'tall'),
march=('',(170,240),(260,170),62,72,.14,'dense'),
vieux=('Vieux quartier',(-330,90),(260,190),48,54,.28,'dense'),
haut=('',(-300,-200),(290,190),52,58,.2,'dense'),
gare=('',(-120,-420),(230,160),56,64,.16,'dense'),
galim=('Quartier nord',(330,-330),(230,220),56,62,.2,'dense'),
nord=('Haut plateau',(-110,-660),(330,170),66,76,.32,'loose'),
nordo=('',(-620,-560),(270,230),70,82,.34,'loose'),
norde=('',(440,-680),(260,150),70,80,.34,'loose'),
est=('Quartier est',(610,60),(210,250),62,70,.24,'dense'),
lot=('Lotissement',(400,190),(130,190),54,84,.04,'villa'),
sud=('Terres rouges',(190,430),(300,150),57,64,.32,'dense'),
sudo=('Bas-fonds',(-330,360),(290,190),57,64,.38,'dense'),
bas=('Quartier sud',(-60,650),(330,150),60,68,.34,'loose'),
sude=('',(480,620),(270,150),60,68,.34,'loose'),
ouest=('',(-790,60),(150,330),68,78,.32,'loose'),
souest=('',(-430,620),(190,170),64,72,.34,'loose'),
nest=('',(610,-330),(170,220),62,70,.32,'loose'),
vallee=('',(880,60),(70,330),150,170,.25,'farm'))
BIG=dict(
marche=((138,70),208,176,0),
betail=((640,238),70,92,0),
gare=((-262,-335),104,96,.4),
etang=((-622,452),46,66,.3))
HILLS=[];FIXED=[]
BOUNDS=(-878,928,-812,760)
SEED=7
VIEW=(-930,-870,980,820)
FIELDS=[(905,-60),(915,130),(850,-20),(890,215),(700,-690),(850,-620),(850,-500),(860,-380),(700,-560),(900,-300),(780,30),(890,430),(870,520),(890,620),(-790,-440),(-850,-240),(-780,-200)]
MONUMENT=(0,-150)
ROUNDABOUTS=[MONUMENT]
LABELS=[('Grand marché',138,70),('Marché au bétail',640,238),('Gare routière',-262,-335),('Monument du benskineur',-10,-190),('Bananeraies',890,60),('→ Bamenda',-470,-790),('→ Nkongsamba',850,370)]
def draw_big(d,T,rect,oval,rnd):
    def at(n,u,v): c,w,h,a=BIG[n];return (c[0]+u*w*math.cos(a)-v*h*math.sin(a),c[1]+u*w*math.sin(a)+v*h*math.cos(a))
    cols=[(196,92,60),(70,110,150),(206,170,80),(158,134,108),(120,150,110)]
    c,w,h,a=BIG['etang'];oval(c,w*.5,h*.5,a,(104,138,80));oval(c,w*.4,h*.42,a,(70,130,150))
    for n in('marche','betail','gare'): rect(*BIG[n],(190,180,150),(120,105,85))
    for i in range(14):
        for v in(-.34,-.18,-.02,.14,.3):
            if i%3!=2: rect(at('marche',-.45+i*.069,v),12,20,BIG['marche'][3],rnd.choice(cols))
    a=BIG['betail'][3];rect(at('betail',-.22,-.2),30,14,a,(150,150,156));[rect(at('betail',u,v),18,14,a,(150,112,74)) for u,v in((.2,-.25),(.2,.22),(-.2,.25))]
    a=BIG['gare'][3];rect(at('gare',0,-.25),46,16,a,(150,120,100));[rect(at('gare',-.36+i*.144,.2),5,14,a,rnd.choice(cols)) for i in range(6)]

# Who lives along the small streets of each quarter, and along its large roads: the names of `Life`.
LIFE=dict(centre=['homes'],march=['old-homes','homes','homes'],vieux=['old-homes']*5+['homes','trade'],haut=['old-homes','homes'],gare=['homes','old-homes'],galim=['homes','old-homes'],nord=['homes','old-homes','quiet'],nordo=['homes','quiet'],norde=['homes','quiet'],est=['trade','old-homes','homes'],lot=['new-homes','new-homes','homes'],sud=['old-homes']*3+['homes','trade'],sudo=['old-homes']*2+['homes','trade','lowland'],bas=['homes','old-homes'],sude=['homes','old-homes'],ouest=['homes','quiet'],souest=['lowland','homes'],nest=['homes','old-homes'],vallee=['quiet'])
BIGLIFE=dict(centre='axis',march='trade',gare='avenue',vieux='homes',haut='homes',vallee='open-road')
QUALITY={'route de Bafoussam':.88,'rue du marche':.45}
LANES=(63,113,163,213) # the lanes of the market, between two streets across
ACROSS=(-10,150)
def edit(R,keep):
    # the roads end on the ring around the rider
    x0,z0=MONUMENT;ring=[(round(x0+20*math.cos(k*math.pi/4),1),round(z0+20*math.sin(k*math.pi/4),1)) for k in range(8)]
    for i,(c,q,n) in enumerate(R):
        if MONUMENT not in q: continue
        first=q[0]==MONUMENT;q=[v for v in q if math.dist(v,MONUMENT)>34]
        end=q[0] if first else q[-1];g=min(ring,key=lambda r:math.dist(r,end))
        R[i]=(c,[g]+q if first else q+[g],n);keep[i].add(g)
    # no small street comes this near to the two monuments
    for i,(c,q,n) in enumerate(R):
        near=lambda v: math.dist(v,MONUMENT)<30 or (v[0]>0 and math.dist(v,(17.2,163))<17)
        if c==0 and any(near(v) for v in q): print('the monuments take',q,file=sys.stderr);R[i]=(c,[],n)
    # the ground of the straight street is laid in pieces of 20 m, so it starts and ends on one
    for i,(c,q,n) in enumerate(R):
        if n!='grande rue': continue
        for z in(-120,-10,180):
            if (0,z) not in q: q.append((0,z))
        q.sort(key=lambda v:-v[1]);cut=[q.index((0,z)) for z in(180,-10,-120)]
        for part in(q[:cut[0]+1],q[cut[2]:]): R.append((c,part,'bout de la grande rue'));keep.append(set(part))
        R.append((c,q[cut[0]:cut[1]+1],'grande rue du marche'));keep.append(set(q))
        R[i]=(c,q[cut[1]:cut[2]+1],n);keep[i]|={(0,-10),(0,-120)}
        break
    R.append((0,ring+[ring[0]],'!open-road .86'));keep.append(set(ring))
    def own(q,life,quality): R.append((0,q,'!%s %.2f'%(life,quality)));keep.append(set(q))
    # the bus station: a street around its yard
    own([(-208,-359),(-216,-312),(-250,-287),(-292,-296),(-318,-340),(-322,-420)],'station',.35)
    # past the cattle
    own([(640,302),(640,250),(640,190)],'old-homes',.1)
    # the market: four lanes, and a street at each end from the main street to the one behind
    for z,x1 in zip(ACROSS,(281,273)): own([(0,z)]+[(x,z) for x in LANES]+[(x1,z)],'trade',.3)
    for x in LANES: own([(x,ACROSS[0]),(x,ACROSS[1])],'trade',.1)
