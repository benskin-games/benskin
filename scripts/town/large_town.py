"""The large town. x goes east, z goes south, in metres."""
# fmt: off
LARGE=[(560,-1420),(690,-1200),(676,-1000),(650,-830),(572,-670),(552,-500),(550,-330),(556,-160),(606,-10),(672,110),(708,250),(706,390),(728,520),(752,630),(770,790)]
BROOK=[(1520,-900),(1360,-850),(1230,-790),(1110,-700),(1020,-610),(968,-500),(945,-390),(872,-300),(788,-215),(712,-118),(662,-30),(634,48)]
WEST=[(-420,-1420),(-330,-1230),(-268,-1090),(-226,-955),(-152,-835),(-98,-710),(-82,-570),(-98,-420),(-80,-290),(-92,-170),(-66,-60),(-74,50),(-108,170),(-150,290),(-182,400),(-178,500),(-200,610),(-190,790)]
SH=[(-1500,770),(-1000,748),(-820,728),(-650,722),(-500,734),(-380,722),(-290,698),(-190,682),(-90,680),(20,692),(130,712),(260,722),(400,742),(520,752),(630,745),(700,722),(770,712),(840,722),(920,738),(1040,732),(1190,738),(1400,765),(2000,800)]
RIVERS=[(LARGE,10),(BROOK,2.4),(WEST,2.4)] # points, width in metres
SHORE=SH # [] without a sea
ART={ # name: (class, points). class 2 = main road, 1 = second road
'grand boulevard':(2,[(0,-330),(0,-150),(0,30),(0,230)]),
'route du nord':(2,[(0,-330),(10,-450),(45,-580),(62,-700),(36,-830),(0,-930),(-8,-1040),(-50,-1160)]),
'route du marche':(2,[(0,230),(18,330),(60,430),(92,540),(112,640)]),
'corniche':(1,[(-740,540),(-680,610),(-600,640),(-430,655),(-300,618),(-198,600),(-60,612),(112,640),(270,652),(420,668),(540,668),(660,640),(748,612),(850,628),(1000,650),(1185,655)]),
'route ouest':(2,[(0,-150),(-95,-168),(-200,-180),(-330,-172),(-450,-130),(-555,-40),(-628,90),(-645,240),(-610,380),(-570,500),(-600,640)]),
'route de luniversite':(2,[(-200,-180),(-150,-265),(-138,-350),(-135,-460),(-160,-580),(-235,-680),(-345,-745),(-455,-830),(-560,-950),(-640,-1050)]),
'avenue des ministeres':(2,[(45,-580),(155,-560),(275,-515),(400,-470),(480,-440),(551,-428),(640,-448),(760,-470),(870,-480),(962,-520),(1065,-570),(1185,-610)]),
'route des usines':(2,[(400,-470),(412,-600),(372,-720),(392,-840),(472,-950),(565,-1015),(625,-1017),(740,-1000),(800,-985),(960,-1000),(1002,-1001.9),(1138,-1007.9),(1185,-1010)]),
'lien gare':(1,[(392,-840),(260,-895),(125,-930),(0,-930)]),
'diagonale':(2,[(400,-470),(325,-365),(225,-270),(110,-195),(0,-150)]),
'avenue neuve':(2,[(400,-470),(440,-340),(452,-220),(440,-92),(405,40),(345,150),(300,260),(200,350),(60,430)]),
'avenue de lest':(2,[(0,-150),(130,-128),(280,-122),(440,-92),(525,-98),(625,-119),(650,-128),(755,-107),(810,-92),(940,-60),(1080,-22),(1185,12)]),
'rive est':(1,[(760,-470),(720,-360),(692,-240),(650,-128)]),
'route du port':(2,[(940,-60),(902,60),(852,180),(832,300),(856,430),(925,535),(1000,650)]),
'route de lhopital':(1,[(940,-60),(968,-170),(1012,-290),(1072,-400),(1065,-570)]),
'route du stade':(1,[(345,150),(432,228),(505,325),(562,440),(556,560),(540,668)]),
'pont du stade':(1,[(505,325),(620,318),(708,322),(832,300)]),
'route des champs':(1,[(60,430),(-60,428),(-140,418),(-235,393),(-300,372),(-430,362),(-610,380)]),
'route du vieux quartier':(1,[(0,30),(-40,31),(-125,26),(-190,18),(-330,34),(-480,52),(-628,90)]),
'route des casses':(1,[(760,-470),(792,-640),(848,-780),(905,-890),(960,-1000)]),
'piste ouest':(1,[(-345,-745),(-490,-650),(-585,-490),(-600,-290),(-555,-40)]),
'pont du boulevard':(1,[(45,-580),(-40,-590),(-125,-588),(-160,-580)]),
}
# key=(label, middle, radii, metres between streets along a road, the same between small streets,
#      wobble 0 (planned) to 0.4 (nobody planned it), kind of houses). '' = no label. Overlap them: quarters must meet.
Q=dict(
gare=('Gare routière',(-20, -1040),(218.5,138.0),62,75,0.12,'dense'),
univ=('Université',(-385, -840),(187.5,175.0),110,120,0.15,'campus'),
usines=('Usines',(300, -760),(231.0,187.0),120,130,0.06,'big'),
casses=('Casses',(960, -890),(170,120),100,100,0.25,'loose'),
minist=('Ministères',(330, -470),(195.5,138.0),105,115,0.05,'office'),
resid=('Résidences',(790, -520),(187.5,187.5),62,95,0.02,'villa'),
carr=('Carrière',(1090, -500),(90,110),200,200,0.3,'none'),
vieux=('Vieux quartier',(-330, 0),(275.0,165.0),46,52,0.34,'dense'),
centre=('Centre',(40, -20),(189.0,220.5),60,70,0.08,'tall'),
neuf=('Quartier neuf',(390, 20),(195.5,218.5),58,84,0.03,'villa'),
hop=('Hôpital',(1000, -190),(195.0,182.0),80,95,0.1,'dense'),
mosq=('Mosquée',(1010, 190),(199.5,199.5),44,50,0.36,'dense'),
march=('Marché',(80, 440),(231.0,165.0),50,58,0.2,'dense'),
stade=('Stade',(480, 400),(149.5,172.5),120,120,0.1,'loose'),
pech=('Pêcheurs',(530, 640),(195.0,104.0),55,60,0.3,'loose'),
port=('Port',(1010, 560),(216.0,132.0),100,110,0.05,'big'),
bas=('Bas-fonds',(-640, 480),(130,190),50,56,0.4,'dense'),
champs=('Plantations',(-390, 330),(200,130),150,170,0.25,'farm'),
cnord=('',(150, -370),(190,170),62,72,0.16,'dense'),
rive=('',(655, -300),(95,190),58,80,0.1,'villa'),
nord=('',(150, -690),(150,170),62,78,0.2,'dense'),
estmid=('',(800, 60),(120,190),60,66,0.25,'dense'),
sud=('',(300, 520),(190,140),58,66,0.25,'dense'),
ouest=('',(-470, -60),(150,90),56,62,0.3,'dense'))
# large places that keep their own inside: middle, width, depth, angle
BIG=dict(
stade=((474, 462), 128, 100, 1.15),
campus=((-318, -862), 150, 104, 0.66),
hopital=((902, -196), 76, 92, 0.12),
port=((1085, 690), 190, 34, 0.03),
carriere=((1132, -474), 84, 96, 0.4),
mosquee=((892, 150), 46, 46, 0.4),
marche=((18, 474), 78, 52, -0.1),
usine=((478, -750), 120, 96, -0.2),
centrale=((300, -812), 70, 52, 0.2),
gare=((52, -1010), 66, 84, 0.05),
casse1=((836, -806), 24, 34, -0.4),
casse2=((950, -940), 24, 34, -0.4),
eglise=((-118, -36), 26, 38, 0.1))
HILLS=[((-281,-386),165)] # middle, radius: no street grows there by itself
FIXED=[[(-268.0, -392.0), (-318.0, -412.0), (-366.0, -420.0), (-415.0, -408.0), (-465.0, -412.0)], [(-268.0, -392.0), (-215.0, -408.0), (-178.0, -400.0), (-137, -408)], [(-225.0, -335.0), (-270.0, -312.0), (-325.0, -325.0), (-360.0, -370.0), (-366.0, -420.0), (-340.0, -465.0), (-295.0, -485.0), (-245.0, -478.0)], [(-360.0, -370.0), (-398.0, -340.0), (-435.0, -300.0)], [(-325.0, -325.0), (-318.0, -285.0), (-310.0, -240.0)], [(-340.0, -465.0), (-375.0, -510.0), (-400.0, -570.0)], [(-295.0, -485.0), (-288.0, -535.0), (-270.0, -593.0)], [(-150, -265), (-190, -300), (-225.0, -335.0), (-268.0, -392.0), (-245.0, -478.0), (-205.0, -540.0)], [(-350.0, -650.0), (-352.0, -600.0)], [(-440.0, -520.0), (-484.0, -545.0), (-468.0, -588.0), (-400.0, -570.0)], [(-352.0, -600.0), (-270.0, -593.0), (-160, -580)], [(-352.0, -600.0), (-400.0, -570.0), (-440.0, -520.0), (-465.0, -465.0), (-465.0, -412.0), (-462.0, -360.0), (-435.0, -300.0), (-385.0, -255.0), (-310.0, -240.0), (-230.0, -245.0), (-170.0, -265.0)]] # lanes drawn by hand
# where no small street goes (x from, to, z from, to): the quarry, the hospital and its wards, the school, the
# port and its quay, the factories, the university, the power station, the mosque. The first one is a shed
AREAS=[(354,378,456,486),(968,1184,-996,-764),(974,1040,-290,-177),(1052,1092,-253,-191),(837,941,-144,-80),(1005,1099,561,648),(904,1044,662,705),(424,536,-868,-600),(-456,-280,-1100,-860),(262,338,-836,-788),(886,950,90,168)]
BOUNDS=(-752,1185,-1150,840)
SEED=12
VIEW=(-800,-1190,1230,840)
STRAIGHT=('grand boulevard',)
FIELDS=[(-440,310),(-520,410),(-380,430),(-470,520),(-330,300),(-360,520),(-250,480),(-250,300),(-430,240),(-540,300)]
ROUNDABOUTS=[(400,-470)]
LABELS=[('Colline',-290,-400)]
import math
def at(n,u,v): c,w,h,a=BIG[n];return (c[0]+u*w*math.cos(a)-v*h*math.sin(a),c[1]+u*w*math.sin(a)+v*h*math.cos(a))
def draw_big(d,T,rect,oval,rnd):
    B=BIG;yard=(190,180,150)
    for n in('usine','centrale','port','marche','gare','hopital','mosquee','casse1','casse2','eglise'): rect(*B[n],yard,(120,105,85))
    c,w,h,a=B['stade'];oval(c,w/2,h/2,a,(150,140,132));oval(c,w*.38,h*.34,a,(170,96,70));oval(c,w*.3,h*.25,a,(104,160,84))
    c,w,h,a=B['campus'];rect(c,w,h,a,(126,164,92));[rect(at('campus',u,v),34,12,a,(180,150,110)) for u in(-.36,0,.36) for v in(-.42,.42)]
    [rect(at('hopital',0,v),58,13,B['hopital'][3],(196,186,176)) for v in(-.34,0,.34)]
    cols=[(176,72,52),(60,104,140),(196,150,60),(90,130,96)]
    [rect(at('port',-.46+i*.077,v),12,6,B['port'][3],rnd.choice(cols)) for i in range(13) for v in(-.32,0,.32)]
    c,w,h,a=B['carriere'];oval(c,w*.55,h*.55,a,(168,150,128));oval(c,w*.4,h*.4,a,(140,122,102));oval(c,w*.24,h*.24,a,(112,98,84))
    rect(B['mosquee'][0],28,28,.4,(214,206,190));oval(B['mosquee'][0],9,9,0,(84,140,110))
    [rect(at('marche',u,v),9,7,B['marche'][3],rnd.choice([(196,92,60),(70,110,150),(206,170,80),(158,134,108)])) for u in(-.4,-.24,-.08,.08,.24,.4) for v in(-.34,-.1,.14,.38)]
    [rect(at('usine',u,v),46,32,B['usine'][3],(150,150,156)) for u in(-.25,.25) for v in(-.24,.24)]
    [oval(at('centrale',u,0),10,10,0,(130,130,138)) for u in(-.25,.12)]
    rect(at('gare',0,-.25),46,18,B['gare'][3],(150,120,100));[rect(at('gare',-.36+i*.144,.2),5,14,B['gare'][3],rnd.choice(cols)) for i in range(6)]
    rect(B['eglise'][0],12,28,.1,(190,170,150))

# for export.py: who lives along the small streets of each quarter, and along its large roads (the names of `Life` in the game)
# The order counts: with it, the lane that ends at the port has old homes, which leave room for its containers.
LIFE=dict(gare=['homes','old-homes','trade'],univ=['students','students'],usines=['works','works'],casses=['old-homes','quiet'],minist=['homes'],resid=['estate'],carr=['quiet'],vieux=['old-homes']*6+['trade','quiet'],centre=['homes','homes','trade'],neuf=['new-homes']*3+['homes'],hop=['homes'],mosq=['crafts']*3+['old-homes']+['crafts']*2,march=['trade','old-homes','old-homes','homes'],stade=['homes'],pech=['fishers'],port=['port'],bas=['lowland'],champs=['quiet'],cnord=['homes','homes','old-homes'],rive=['estate','homes'],nord=['homes','old-homes'],estmid=['homes'],sud=['old-homes','homes'],ouest=['old-homes'])
BIGLIFE=dict(univ='campus',gare='station',centre='axis',minist='ministries',resid='estate',march='trade',cnord='avenue',champs='open-road',carr='open-road',usines='works',casses='homes',pech='fishers')
PAVED=('resid','rive') # their small streets have paving stones
QUALITY={'grand boulevard':.4,'diagonale':.25} # 0 is bare earth, 1 smooth asphalt
# the large power lines, from place to place. The first one starts at the power station, each other one on a line before it
POWER=[[(392,-840),(0,-930),(-7,-1030)],[(392,-840),(414,-484)],[(414,-484),(45,-580),(-160,-580)],[(414,-484),(760,-470),(1065,-570)],[(45,-580),(0,-330),(0,-150),(0,230),(60,430)],[(0,-150),(440,-92),(940,-60),(902,60),(832,300),(1000,650)],[(440,-92),(345,150),(505,325)],[(0,-150),(-330,-172),(-628,90),(-610,380)]]
def edit(R,keep):
    # R: [class, points, name] of each street. keep: the corners of each one that must stay
    import sys
    # the roundabout of the ministries: the roads end on its ring
    C0=(400.0,-470.0);RING=[(round(400+20*math.cos(k*math.pi/4),2),round(-470+20*math.sin(k*math.pi/4),2)) for k in range(8)]
    for i,(c,q,n) in enumerate(R):
        if C0 not in q: continue
        parts=[];cur=[]
        for v in q:
            if v==C0: parts.append((cur,1));cur=[]
            else: cur.append(v)
        parts.append((cur,0));R[i]=(c,[],n)
        for m,(part,before) in enumerate(p for p in parts if p[0]):
            part=[v for v in part if math.dist(v,C0)>34]
            near=part[-1] if before else part[0];g=min(RING,key=lambda r:math.dist(r,near))
            part=part+[g] if before else [g]+part
            R.append((c,part,n));keep.append(set(keep[i])|{g})
    R.append((2,RING+[RING[0]],'le rond-point'));keep.append(set(RING))
    # the stadium stands straight: its walls lie along x and z
    S0=(385.0,340.0,545.0,470.0)
    def hits(q):
        return any(S0[0]<a[0]+(b[0]-a[0])*t/20<S0[2] and S0[1]<a[1]+(b[1]-a[1])*t/20<S0[3] for a,b in zip(q,q[1:]) for t in range(21))
    for i,(c,q,n) in enumerate(R):
        if c==0 and q and hits(q): print('stadium takes',i,q,file=sys.stderr);R[i]=(c,[v for v in q if v[0]<S0[0]-25],n)
    def own(q,life,quality):
        R.append((0,q,'!%s %.2f'%(life,quality)));keep.append(set(q))
    own([(458.0,258.3),(385.0,330.0),(385.0,352.0),(385.0,400.0),(385.0,471.0),(385.0,500.0)],'trade',.6)
    own([(358.8,504.0),(385.0,500.0),(480.0,490.0),(563.2,456.1)],'old-homes',.05)
    own([(366.8,358.8),(385.0,352.0)],'old-homes',.25)
    # bridges of planks, which the people of the old quarter built themselves
    own([(-126.2,130.1),(-72.0,111.7)],'old-homes',.15)
    own([(-93.9,-48.7),(0.0,-62.7)],'old-homes',.15)
    own([(-178.9,152.9),(-80.9,176.3)],'old-homes',.15)
    # behind the school, whose classrooms look at it: `hospital.rs`
    own([(958.4,-132.2),(860.0,-156.0),(820.0,-144.0)],'homes',.3)
    # and the corner of the road beside the pharmacy of the hospital
    for i,(c,q,n) in enumerate(R):
        if n=='route de lhopital': keep[i].add(min(q,key=lambda v:math.dist(v,(968.0,-170.0))))
    for i,(c,q,n) in enumerate(R):
        if c or n[:1]=='!' or not q: continue
        if sorted((q[0],q[-1]))==[(0.0,-124.0),(42.6,-142.1)]: R[i]=(c,[],n);continue
        parts=[[]]
        for v in q:
            if any(a<v[0]<b and e<v[1]<f for a,b,e,f in AREAS): parts.append([])
            else: parts[-1].append(v)
        if len(parts)==1: continue
        R[i]=(c,[],n)
        for part in parts:
            if len(part)>1: R.append((c,part,n));keep.append(set(keep[i])&set(part)|{part[0],part[-1]})
    # What the quarters add comes last: a new road before the others would give them new ruts
    def late(q,life,quality): own(q,life,quality);R[-1]=(0,q,'!'+R[-1][2])
    # the coast road at the port
    PIER=(907.7,637.6)
    i=next(i for i,(c,q,n) in enumerate(R) if n=='corniche' and any(math.dist(v,PIER)<7 for v in q))
    c,q,n=R[i];k=min(range(len(q)),key=lambda k:math.dist(q[k],PIER));R[i]=(c,q[:k+1],n)
    late([q[k],(1000.0,650.0),(1103.7,653.7),q[-1]],'port',.33);R[-1]=(0,R[-1][1],'!!='+R[-1][2][2:])
    late([(1137.9,468.7),(1038.0,414.8)],'port',.27)
    # around the pit of the quarry, and through it: `quarry.rs` has the same corners
    late([(1150.0,-800.0),(1006.0,-806.0),(1002.0,-1001.9)],'quarry',.15)
    late([(1150.0,-800.0),(1143.0,-936.0),(1138.0,-1007.9)],'quarry',.05)
    # behind the wards of the hospital
    late([(1070.3,-164.4),(1103.4,-261.0),(1056.4,-359.3)],'homes',.34)
    late([(1103.4,-261.0),(1180.0,-234.4)],'old-homes',.2)
    # the factories: a lane past the power station, a loop for the trucks with a dark short cut through
    # it, and two lanes where the workers live, one of them over the river
    late([(378.7,-800.7),(352.0,-790.0),(332.0,-797.0),(326.0,-815.0),(326.0,-840.0),(331.2,-865.5)],'works',.35)
    late([(382.8,-680.4),(432.0,-672.0),(474.0,-690.0),(490.0,-735.0),(487.0,-790.0),(462.0,-832.0),(413.7,-879.1)],'works',.45)
    late([(372.0,-760.4),(431.0,-752.0),(489.0,-757.0)],'quiet',.1)
    late([(490.0,-735.0),(530.0,-727.0),(562.0,-713.0),(616.0,-686.5),(629.7,-655.3)],'homes',.3)
    late([(412.0,-600.0),(470.0,-613.0),(530.0,-645.0),(540.0,-690.0),(530.0,-727.0)],'homes',.2)
    # the paths of the university: from the avenue to the faculty, around its lawns and across them
    late([(-418.7,-798.3),(-404.0,-842.0),(-390.0,-882.0)],'campus',.5)
    late([(-390.0,-882.0),(-418.0,-906.0),(-428.0,-960.0),(-416.0,-1022.0),(-378.0,-1058.0)],'campus',.5)
    late([(-390.0,-882.0),(-345.0,-880.0),(-316.0,-904.0),(-305.0,-960.0),(-322.0,-1022.0),(-378.0,-1058.0)],'students',.4)
    late([(-390.0,-882.0),(-385.0,-965.0),(-378.0,-1058.0)],'quiet',.1)
    late([(-479.7,-923.8),(-428.0,-960.0)],'students',.15)
    # the path of the fishermen between the coast road and the beach
    late([(420.0,668.0),(432.0,694.0),(470.0,706.0),(520.0,710.0),(570.0,703.0),(606.2,681.8)],'fishers',.08)
