"""The mountain town, Nkongsamba. x goes east, z goes south, in metres. Lele is at 0, 20."""
# fmt: off
RIVERS=[]
SHORE=[]
HILLS=[]
ART={ # name: (class, points). class 2 = main road, 1 = second road
'avenue de Lele':(2,[(0,-230),(0,-120),(0,20),(0,170)]),
'nationale':(2,[(-265,960),(-205,810),(-190,660),(-235,540),(-325,440),(-395,330),(-415,200),(-385,70),(-330,-40),(-335,-150),(-390,-270),(-430,-400),(-405,-540),(-320,-650),(-210,-725),(-90,-790)]),
'route de la mairie':(2,[(-235,540),(-228,425),(-210,315),(-155,205),(-85,95),(0,20)]),
'rue du commerce':(2,[(0,20),(95,10),(150,-80),(180,-190),(165,-310),(135,-440),(175,-550),(265,-640),(325,-720),(300,-790),(235,-800)]),
'avenue du plateau':(2,[(0,-120),(-70,-150),(-140,-195),(-230,-175),(-335,-150)]),
'rue du marche':(1,[(95,10),(140,110),(150,215),(235,310),(340,400),(400,520),(480,650)]),
'rue de la gare':(1,[(0,-62),(-60,-48),(-115,-48),(-170,-48),(-250,-30),(-330,-40)]),
'rue des marchands':(1,[(0,120),(70,121),(142,140)]),
'boulevard sud':(1,[(-210,315),(-125,285),(-55,215),(0,170),(75,190),(150,215)]),
'rue ouest':(1,[(0,170),(-40,280),(-130,360),(-170,470),(-150,590),(-100,690),(-55,800)]),
'transversale':(1,[(-235,540),(-150,522),(10,500),(150,450),(340,400),(450,340),(565,290)]),
'route de lest':(1,[(140,110),(260,65),(400,70),(515,125),(575,210),(565,290),(520,390),(450,470),(400,520)]),
'route de lhopital':(1,[(0,-230),(-40,-320),(-95,-400),(-130,-500),(-190,-610),(-210,-725)]),
'lien de lhopital':(1,[(-40,-320),(60,-335),(165,-310)]),
'rue de la mission':(1,[(0,-230),(60,-195),(108,-135),(150,-80)]),
'route basse':(1,[(-190,660),(-60,690),(80,625),(220,590),(330,560),(400,520)]),
'montee de la cathedrale':(1,[(165,-310),(240,-300),(292,-235),(290,-160),(235,-95),(150,-80)]),
'rue du nord':(1,[(-95,-400),(20,-510),(135,-440)]),
'route de louest':(1,[(-430,-400),(-545,-430),(-650,-375),(-705,-280)]),
'rue haute':(1,[(-320,-650),(-190,-610),(-50,-650),(80,-690),(165,-770),(235,-800)]),
}
# key=(label, middle, radii, metres between streets along a road, the same between small streets, wobble, houses)
Q=dict(
centre=('Carrefour Chapeau',(35,70),(200,170),38,46,.12,'tall'),
march=('Sac Café',(100,235),(140,120),44,48,.22,'dense'),
gare=('Train Parti',(-150,-90),(190,180),44,52,.2,'dense'),
mairie=('',(-130,110),(200,170),48,54,.22,'villa'),
poola=('Grande Véranda',(-215,-235),(190,160),58,64,.18,'villa'),
miss=('Première Cloche',(165,-190),(190,190),58,64,.2,'villa'),
hop=('',(-60,-300),(170,170),56,60,.22,'dense'),
neuf=('Numéro Perdu',(330,260),(265,200),50,50,.05,'dense'),
sud=('Petit Pont',(90,470),(240,130),48,52,.34,'dense'),
sudo=('',(-140,420),(120,170),52,56,.28,'dense'),
bas2=('',(-90,640),(130,120),56,60,.3,'loose'),
sest=('',(350,500),(150,130),52,56,.32,'dense'),
ouest=('Vieux Rails',(-370,300),(140,210),58,62,.22,'loose'),
co=('',(-370,40),(120,150),66,72,.25,'dense'),
nordo=('',(-380,-420),(210,190),56,60,.25,'dense'),
nord=('Froid du Matin',(20,-560),(260,170),52,58,.24,'dense'),
norde=('',(240,-560),(150,160),62,70,.26,'loose'),
est=('',(480,150),(110,130),56,60,.25,'dense'))
# large places that keep their own inside: middle, width, depth, angle
BIG=dict(
gare=((-115,-76),92,44,0),
cathedrale=((210,-195),34,30,0),
marche=((68,101),70,26,0),
eglise=((394,96),34,32,.23),
mairie=((-99,84),34,18,-.9),
tribune=((49,-2),30,14,-.05),
terrain=((165,-645),48,76,0),
kiosque=((15,66),12,12,0),
atelier=((-15,-28),12,12,0))
# a street runs beside every landmark: behind the wagons, the two churches and the goals
FIXED=[
[(-190.7,-102.3),(-160,-109),(-118,-108),(-75,-111),(-41,-106)],
[(178,-177),(208,-175.9),(230,-175.9),(240,-182),(243,-195)],
[(333,99),(364.3,110.2),(388.7,115.8),(413,121.5),(440,112),(482,103)],
[(80,-690),(120,-697),(150,-693),(182,-692.5),(210,-686),(238,-667),(265,-640)],
[(125,-597),(150,-598),(182,-596),(202.4,-581.9)]]
BOUNDS=(-780,700,-840,960)
SEED=41
VIEW=(-840,-860,740,1000)
STRAIGHT=('avenue de Lele',)
FIELDS=[]
LABELS=[('Terrain de foot',165,-590),('Vers les hautes herbes',10,-820),('Vers la côte',-150,930)]
def draw_big(d,T,rect,oval,rnd):
    colours=dict(gare=(170,110,80),cathedrale=(70,105,150),marche=(196,92,60),eglise=(160,90,70),mairie=(225,205,150),tribune=(200,85,65))
    for name,(middle,width,depth,angle) in BIG.items():
        rect(middle,width,depth,angle,(116,160,84) if name=='terrain' else (190,180,150),(120,105,85))
        if name in colours: rect(middle,width*.6,depth*.6,angle,colours[name])
LIFE=dict(centre=['homes','trade','homes'],march=['trade','old-homes','homes'],gare=['homes','old-homes'],mairie=['homes'],poola=['estate','homes'],miss=['homes','estate'],hop=['homes','old-homes'],neuf=['homes','old-homes','new-homes'],sud=['old-homes']*4+['lowland'],sudo=['old-homes','homes'],bas2=['lowland','old-homes'],sest=['old-homes'],ouest=['homes','trade','old-homes'],co=['old-homes','homes'],nordo=['homes','old-homes'],nord=['homes','old-homes'],norde=['old-homes','new-homes'],est=['homes'])
BIGLIFE=dict(centre='avenue',march='trade',poola='estate')
BENDS=4
PAVED=()
QUALITY={'avenue de Lele':.6,'nationale':.85,'avenue du plateau':.7}
# the ground lies in squares of 20 m, and the main street ends with one of them
ENDS={(0,-230):(0,-240),(0,170):(0,180)}
def edit(R,keep):
    for i,(c,q,n) in enumerate(R):
        q[:]=[ENDS.get(p,p) for p in q]
        keep[i]={ENDS.get(p,p) for p in keep[i]}
    # what we drew by hand keeps every bend
    for i,(c,q,n) in enumerate(R):
        if n=='hill': keep[i]|=set(q)
    # traders have both sides of the street of the market
    for i,(c,q,n) in enumerate(R):
        if n=='rue des marchands': R[i]=(0,q,'!trade .25')
