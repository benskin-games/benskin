"""The town on the lake, on stilts. x goes east, z goes south, in metres. Everything is drawn by hand for the game."""
import math
# The shore, closed: a tongue of firm land reaches into the lake from the north. Then the island.
LAKE=[
[(-58,-206),(-150,-186),(-255,-214),(-360,-192),(-462,-150),(-505,-40),(-484,80),(-522,215),(-468,345),(-372,420),(-262,520),(-110,566),(50,582),(180,540),(298,560),(412,482),(490,360),(466,235),(520,110),(486,-20),(508,-110),(424,-192),(305,-212),(192,-182),(62,-208),(46,-135),(54,-55),(44,15),(34,72),(-6,94),(-40,58),(-52,-18),(-42,-100)],
[(-20,318),(8,300),(44,306),(62,334),(48,364),(14,372),(-16,350)],
]
RIVERS=[];SHORE=[]
ART={
'grande rue':(2,[(0,-240),(0,40)]),
'route du lac':(2,[(-170,-740),(-117.8,-654.7),(-65.6,-569.4),(-34,-508),(-6,-440),(10,-370),(2,-300),(0,-240)]),
'bout de la digue':(1,[(0,40),(0,66)]),
'rive ouest':(1,[(0,-240),(-100,-226),(-200,-250),(-300,-242),(-400,-226),(-490,-196)]),
'rive est':(1,[(0,-240),(90,-236),(190,-220),(300,-250),(400,-232),(470,-216)]),
# the large boardwalks
'passerelle ouest':(1,[(0,-60),(-60,-52),(-120,-36),(-215,-80),(-320,-52),(-410,-104),(-462,-160),(-490,-196)]),
'passerelle est':(1,[(0,-20),(62,-22),(120,0),(208,-44),(315,-14),(405,-72),(450,-150),(470,-216)]),
'passerelle sud':(1,[(0,66),(4,102),(24,160),(-14,240),(16,302),(26,336),(30,372),(4,430),(48,496)]),
'passerelle sud-ouest':(1,[(4,102),(-70,130),(-172,122),(-262,196),(-368,184),(-430,250)]),
'passerelle sud-est':(1,[(24,160),(118,166),(208,238),(318,214),(410,286)]),
'traverse ouest':(1,[(-215,-80),(-246,20),(-218,104),(-262,196),(-212,300),(-110,330),(16,302)]),
'traverse est':(1,[(208,-44),(236,60),(196,140),(208,238),(172,330),(26,336)]),
}
STRAIGHT=('grande rue','bout de la digue');MAIN=('grande rue',)
FILLS=2;STEP=16;MOST=230
Q=dict(
digue=('La digue',(0,-80),(52,180),60,64,.1,'dense'),
rive=('La rive',(0,-262),(430,62),52,58,.3,'dense'),
ouest=('',(-300,10),(210,170),40,46,.45,'dense'),
souest=('',(-230,270),(190,150),40,46,.45,'dense'),
sud=('',(20,420),(170,130),40,46,.45,'dense'),
est=('',(310,40),(200,170),40,46,.45,'dense'),
sudest=('',(250,290),(190,150),40,46,.45,'dense'),
route=('',(-60,-560),(90,170),400,400,.1,'none'))
BIG=dict(ile=((22,336),70,62,0),place=((104,-262),72,30,0))
HILLS=[];FIXED=[];BOUNDS=(-470,470,-330,520);SEED=5
WATER=('ouest','souest','sud','est','sudest')
LIFE=dict({k:['stilts'] for k in WATER},digue=['lowland'],rive=['homes','lowland'],route=['quiet'])
BIGLIFE=dict(digue='avenue',rive='homes',route='open-road')
LIVES={k:'stilts' for k in ART if k[:4] in('pass','trav')}
QUALITY={'route du lac':.8,'grande rue':.72}
# half the width of the large boardwalks, in metres. The small ones have the width that the game gives them.
WALKS={k:1.9 for k in LIVES}
