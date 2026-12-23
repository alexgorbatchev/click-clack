"""Parts for the door, railway, marble run and shared frame. Usage: render boards <piece>... | all"""
import bpy as B, math, random, os, sys, time
from math import pi, cos, sin, radians, sqrt
from mathutils import Vector, Matrix, Euler
from pathlib import Path
output = Path(".tmp/art").resolve()
output.mkdir(parents=True,exist_ok=True)
B.ops.wm.read_factory_settings(use_empty=True)
s=B.context.scene
s.render.engine="CYCLES"
s.cycles.samples=int(os.getenv("SAMPLES","12"))
s.cycles.max_bounces=5
s.cycles.diffuse_bounces=2
s.cycles.glossy_bounces=3
s.cycles.use_denoising=True
s.cycles.use_adaptive_sampling=True
s.cycles.adaptive_threshold=0.025
s.render.resolution_percentage=100
s.render.film_transparent=True
s.render.image_settings.color_mode='RGBA'
s.render.image_settings.file_format='PNG'
s.render.image_settings.color_depth='8'
s.render.use_persistent_data=True
s.view_settings.view_transform='Khronos PBR Neutral'
s.view_settings.exposure=0.0
s.render.threads_mode='FIXED'
s.render.threads=7
if os.getenv('GPU','1')=='1':
    pref=B.context.preferences.addons['cycles'].preferences
    pref.compute_device_type = 'METAL'
    pref.refresh_devices()
    for d in pref.devices:
        d.use=d.type=='METAL'
        print('compute',d.name,d.use, flush=True)
    if any(d.use for d in pref.devices): s.cycles.device='GPU'
cam=B.data.cameras.new('Macro lens')
cam.type='ORTHO'
cam.clip_end=10000
ob=B.data.objects.new('Camera',cam)
s.collection.objects.link(ob)
s.camera=ob
world=B.data.worlds.new('Studio')
s.world=world
world.use_nodes=True
world.node_tree.nodes['Background'].inputs[0].default_value=(.8,.86,.94,1)
world.node_tree.nodes['Background'].inputs[1].default_value=.26
def light(x,y,z,energy,w,h,c):
    light=B.data.lights.new('Softbox',type='AREA')
    light.energy=energy*1000000
    light.color=c
    light.shape='RECTANGLE'
    light.size=w
    light.size_y=h
    l=B.data.objects.new('Lamp',light)
    s.collection.objects.link(l)
    l.location=(x,-y,z)
    l.rotation_euler=(-Vector(l.location)).to_track_quat('-Z','Y').to_euler()
light(-440,-770,1040,20,590,475,(1,.88,.72))
light(1100,-260,820,4.6,420,990,(.9,.95,1))
light(100,1030,320,1.3,1800,320,(1,.76,.49))
light(-940,120,210,2.5,200,1300,(1,.84,.6))
light(300,-1180,220,7,1600,250,(1,.98,.92))
light(-28,-490,1500,2.2,1000,190,(1,.98,.89))
def color(t):
    if not isinstance(t,str):return t
    return tuple(((int(t[k:k+2],16)/255+.055)/1.055)**2.4 for k in [0,2,4])+(1,)
def mat(name,c,metal=0,rough=.36,coat=.1,grain=0,axis='x',emission=0):
    m=B.data.materials.new(name)
    m.use_nodes=True
    n=m.node_tree.nodes
    link=m.node_tree.links.new
    p=n.get('Principled BSDF')
    def add(kind): return n.new('ShaderNode'+kind)
    def plug(name,v):p.inputs[name].default_value=v
    rgb=color(c)
    plug('Base Color',rgb)
    plug('Metallic',metal)
    plug('Roughness',rough)
    plug('Coat Weight',coat)
    plug('Coat Roughness',rough*.64)
    if emission: plug('Emission Color',rgb); plug('Emission Strength',emission)
    if grain:
        pos=add('TexCoord').outputs['Object']
        def noise(coords,scale,detail=4,twist=.16):
            tx=add('TexNoise')
            tx.inputs['Scale'].default_value=scale
            tx.inputs['Detail'].default_value=detail
            tx.inputs['Roughness'].default_value=.56
            tx.inputs['Distortion'].default_value=twist
            link(coords,tx.inputs['Vector'])
            return tx.outputs[0]
        def vec(v,a,b,operation='MULTIPLY'):
            t=add('VectorMath')
            t.operation=operation
            link(v,t.inputs[0])
            if b is None: t.inputs[1].default_value=a
            else:link(b,t.inputs[1])
            return t.outputs[0]
        def scalar(operation,x,y):
            a=add('Math')
            a.operation=operation
            for i,v in enumerate([x,y]):
                if isinstance(v,(float,int)): a.inputs[i].default_value=v
                else: link(v,a.inputs[i])
            return a.outputs[0]
        warp=noise(pos,.023,2,.12)
        raw=vec(pos,None,scalar('MULTIPLY',warp,7 if not metal else .7),'ADD')
        coord=vec(raw,(.046,.77,.54) if axis=='x' else ((.64,.043,.63) if axis=='y' else (.45,.52,.64)),None)
        mid=noise(coord,.35 if not metal else .95,3,.2)
        grainy=noise(coord,1.67,2,.1)
        fine=noise(pos,2.8,2,0)
        value=scalar('ADD',scalar('ADD',scalar('MULTIPLY',mid,.43),scalar('MULTIPLY',grainy,.37)),scalar('MULTIPLY',fine,.2))
        ramp=add('ValToRGB')
        ramp.color_ramp.elements[0].position=.25
        ramp.color_ramp.elements[1].position=.75
        for pt,f in zip(ramp.color_ramp.elements,[1-grain,1+grain*.55]):
            pt.color=tuple(k*f for k in rgb[:3])+(1,)
        link(value,ramp.inputs[0]);link(ramp.outputs[0],p.inputs['Base Color'])
        link(scalar('ADD',rough-.085,scalar('MULTIPLY',grainy,.17)),p.inputs['Roughness'])
        bump=add('Bump')
        bump.inputs['Strength'].default_value=.55
        bump.inputs['Distance'].default_value=(.19 if metal else 1.3)*grain
        link(value,bump.inputs['Height'])
        link(bump.outputs[0],p.inputs['Normal'])
    return m
gold=mat('Satin brass','E6AC58',.88,.29,.12,.38)
bright=mat('Polished edging','FFCA69',.85,.22,.15,.15)
bronze=mat('Antiqued brass','95521F',.78,.35,.1,.42)
teal=mat('Lagoon','038988',0,.43,.15,.56,'y')
wood=mat('Honey','D69854',0,.45,.12,.58)
red=mat('Vermilion','DB2617',.03,.31,.33,.36,'x')
def finish(o,m,bevel=0,smooth=True):
    if m:o.data.materials.append(m)
    if smooth:
        for poly in o.data.polygons: poly.use_smooth=True
    if bevel:
        be=o.modifiers.new('Soft edge','BEVEL')
        be.width=bevel
        be.segments=6
        be.harden_normals=True
        be.limit_method='ANGLE'
        wt=o.modifiers.new('Studio normals','WEIGHTED_NORMAL')
        wt.keep_sharp=True
    return o
def cube(x,y,z,w,h,d,b,m):
    B.ops.mesh.primitive_cube_add(size=1,location=(x,-y,z))
    o=B.context.object
    o.dimensions=w,h,d
    B.ops.object.transform_apply(location=False,rotation=False,scale=True)
    return finish(o,m,b)
def ball(x,y,z,r,m,dep=1):
    B.ops.mesh.primitive_uv_sphere_add(segments=80, ring_count=48, radius=r, location=(x,-y,z))
    o=B.context.object
    o.scale.z=dep
    return finish(o,m)
def disc(x,y,z,r,d,b,m,axis='z'):
    B.ops.mesh.primitive_cylinder_add(vertices=112, radius=r, depth=d,location=(x,-y,z),rotation=(0,pi/2 if axis=='x' else 0,0) if axis!='y' else (pi/2,0,0))
    return finish(B.context.object,m,b)
def render(name,box,px=2):
    x,y,w,h=box
    ob.location=(x+w/2,-(y+h/2),1800)
    cam.ortho_scale=max(w,h)
    px=float(os.getenv("PX",str(px)))
    s.render.resolution_x=round(w*px)
    s.render.resolution_y=round(h*px)
    s.render.filepath=str(output/(name+'.png'))
    B.ops.render.render(write_still=True)
    print('done',name,time.time(),flush=True)
if 'study' in sys.argv:
    cube(200,340,-20,410,690,36,17,wood)
    cube(200,340,0,358,640,40,19,teal)
    cube(200,360,27,285,130,16,7,gold)
    disc(200,360,53,21,260,5,gold,'x')
    disc(280,360,53,32,50,5,bright,'x')
    ball(149,360,75,44,red)
    for x in (81,319):
        for y in (318,402):ball(x,y,35,12,bright,.67)
    disc(200,160,23,115,20,6,gold)
    disc(200,160,30,96,10,5,bronze)
    render("study",(0,0,400,680))

def outline(w,h,r):
    pts=[]
    for cx,cy,off in [(w/2-r,h/2-r,0),(-w/2+r,h/2-r,90),(-w/2+r,-h/2+r,180),(w/2-r,-h/2+r,270)]:
        for i in range(17):
            a=radians(i*90/16+off)
            pt=(cx+r*cos(a),cy+r*sin(a))
            if pts and (pt[0]-pts[-1][0])**2+(pt[1]-pts[-1][1])**2<.00001:continue
            pts.append(pt)
    if (pts[0][0]-pts[-1][0])**2+(pts[0][1]-pts[-1][1])**2<.00001:pts.pop()
    return pts
def mesh(x,y,z,verts,faces,b,m):
    me=B.data.meshes.new("Toy")
    me.from_pydata(verts,[],faces)
    me.update()
    o=B.data.objects.new("Part",me)
    s.collection.objects.link(o)
    o.location=(x,-y,z)
    return finish(o,m,b)
def slab(x,y,z,pts,d,b,m):
    n=len(pts)
    verts=[(u,v,t) for t in [-d/2,d/2] for u,v in pts]
    faces=[tuple(reversed(range(n))),tuple(range(n,n*2))]
    faces.extend((i,(i+1)%n,n+(i+1)%n,n+i) for i in range(n))
    return mesh(x,y,z,verts,faces,b,m)
def plate(x,y,z,w,h,d,r,b,m):
    return slab(x,y,z,outline(w,h,r),d,b,m)
def hollow(x,y,z,outer,inner,d,b,m):
    n=len(outer)
    assert len(inner)==n
    verts=[(u,v,t) for t,pts in [(-d/2,outer),(d/2,outer),(d/2,inner),(-d/2,inner)] for u,v in pts]
    faces=[]
    for j in range(4):
        a=j*n; k=((j+1)%4)*n
        for i in range(n):faces.append((a+i,a+(i+1)%n,k+(i+1)%n,k+i))
    return mesh(x,y,z,verts,faces,b,m)
def rim(x,y,z,w,h,r,d,wall,b,m):
    return hollow(x,y,z,outline(w,h,r),outline(w-2*wall,h-2*wall,max(.1,r-wall)),d,b,m)
def circle(r):
    return [(cos(i*pi/96)*r,sin(i*pi/96)*r) for i in range(192)]
def ring(x,y,z,r,t,d,b,m):
    return hollow(x,y,z,circle(r),circle(r-t),d,b,m)
def wire(x,y,z,pts,r,m):
    curve=B.data.curves.new('Tube','CURVE')
    curve.dimensions='3D'
    curve.resolution_u=16
    curve.bevel_depth=r
    curve.bevel_resolution=8
    curve.use_fill_caps=True
    sp=curve.splines.new('BEZIER')
    sp.bezier_points.add(len(pts)-1)
    for bp,v in zip(sp.bezier_points,pts):
        bp.co=v[0],-v[1],v[2] if len(v)>2 else 0
        bp.handle_left_type='AUTO';bp.handle_right_type='AUTO'
    o=B.data.objects.new('Pipe',curve)
    s.collection.objects.link(o)
    o.location=(x,-y,z)
    curve.materials.append(m)
    return o
def cut(o,remove):
    bo=o.modifiers.new('Carve','BOOLEAN')
    bo.operation="DIFFERENCE"
    bo.solver="EXACT"
    bo.object=remove
    B.context.view_layer.objects.active=o
    while o.modifiers.find(bo.name)>0:
        B.ops.object.modifier_move_up(modifier=bo.name)
    B.ops.object.modifier_apply(modifier=bo.name)
    B.data.objects.remove(remove,do_unlink=True)
    return o
def twist(o,degrees):
    o.rotation_euler.z-=radians(degrees)
    return o
def bolt(x,y,z,r=9,ang=None):
    disc(x,y,z+.4,r*1.14,1.7,.7,bronze)
    disc(x,y,z+1,r,2.4,.9,gold)
    ball(x,y,z+1.85,r*.99,bright,.67)
    if ang is not None:
        # Dark brass slot wraps the domed fastener.
        line=wire(x,y,z+1.86,[(-r*.86,0,r*.34),(-r*.48,0,r*.58),(0,0,.66*r),(r*.48,0,r*.58),(r*.86,0,.34*r)],r*.103,dark)
        twist(line,ang)
def clear():
    for o in list(s.objects):
        if o.type in ['MESH','CURVE']:B.data.objects.remove(o,do_unlink=True)
def catcher(z=0):
    B.ops.mesh.primitive_plane_add(size=4000,location=(0,0,z))
    a=B.context.object
    a.is_shadow_catcher=True
    return a
dark=mat('Bakelite','242230',.15,.38,.16,.3)

turq=mat('Turquoise','068982',0,.44,.17,.56)
petrol=mat('Pacific','005452',0,.42,.2,.55,'y')
chestnut=mat('Chestnut','784627',0,.44,.1,.7,'y')
walnut=mat('Polished walnut','9D5930',0,.4,.15,.72)
umber=mat('Shadow','311710',0,.69,.1,.55)
yellow=mat('School bus','FFB309',.025,.34,.31,.35)
cobalt=mat('Blueberry','086DC3',.04,.29,.38,.32,'y')
black=mat('Iron','171821',.42,.36,.15,.28)
marine=mat('Harbor','243E57',.065,.4,.2,.47)
pine=mat('Light pine','F0C086',0,.45,.11,.49)
cream=mat('Birch','FFE2B3',.02,.36,.19,.31)
emerald=mat('Peapod','41AC3E',0,.31,.23,.35)
ink=mat('Slot','151018',.02,.56,.01,.28)
brown=mat('Maple','C17032',.01,.4,.22,.53)
silver=mat('Foot','928880',.85,.3,.15,.25)
jade=mat('Jade','08716B',.02,.37,.27,.42)
ribbon=mat('Berry','C82012',0,.34,.33,.41)
copper=mat('Copper','CD8542',.8,.35,.15,.4)
orange=mat('Marmalade','E88420',.03,.33,.28,.38)
lemon=mat('Burnished yellow','EB9815',.07,.36,.2,.44)

def doorframe():
    plate(200,338,-38,398,674,24,35,10,petrol)
    plate(200,338,-24,370,650,16,32,6,umber)
    plate(200,338,-16,346,628,10,30,4,chestnut)
    rim(200,338,-12,362,645,34,19,19,6,walnut)
    rim(200,338,-8,388,667,36,21,21,6,umber)
    rim(200,338,1,398,674,37,21,24,6,turq)
    # Shelves and raised molding behind the door.
    rim(200,279,-6,314,332,35,8,12,3,bronze)
    rim(200,279,-3,310,328,33,9,9,4,wood)
    plate(200,450,1,324,22,21,9,5,walnut)
    plate(200,446,9,324,10,13,4,3,wood)
    plate(200,553,-4,198,79,19,39,5,umber)
    plate(200,551,6,192,74,20,36,9,jade)
    for x in (174,206):
        for dy,angle in [(-11,38),(11,-38)]:twist(plate(x+9,551+dy,19,39,11,10,5,3,cream),angle)
def doorface():
    cut(plate(200,338,1,342,618,19,23,7,teal),disc(200,166,0,101,80,0,None))
    # Brass porthole
    ring(200,166,12,124,23,13,5,bronze)
    ring(200,166,18,121,20,13,4,gold)
    ring(200,166,11,106,7,37,2,umber)
    ring(200,166,27,124,21,14,4,gold)
    ring(200,166,31,125,4,7,1.8,bright)
    ring(200,166,31,105,4,8,1.9,bright)
    for i in range(8):
        a=pi*i/4
        bolt(200+114*cos(a),166+114*sin(a),34,7.7)
    # Slide plate
    plate(190,372,16,282,136,17,19,6,bronze)
    plate(190,370,22,281,133,14,19,5,gold)
    rim(190,370,29,275,126,17,4,3,1.2,bright)
    for x in (68,312):
        for y in (323,417):bolt(x,y,30,10.5)
    plate(161,372,29,199,36,6,18,2,bronze)
    plate(161,372,32,196,30,4,15,2,umber)
    # Lock and pull mounts
    for x in (217,320):
        disc(x,521,17,27,15,5,bronze)
        disc(x,521,26,25,8,3,gold)
        disc(x,521,30,20,5,2,bright)
    disc(116,545,15,64,15,5,bronze)
    disc(116,545,24,62,14,6,gold)
    ring(116,545,30,60,4,4,1.6,bright)
    disc(116,545,31,49,5,2,umber)
    disc(116,545,34,45,7,2,bronze)
    disc(116,545,37,43,5,2,gold)
    for x in (61,171):bolt(x,545,31,5,-45)
    for y in (98,578):
        plate(39,y,17,18,100,12,7,3,gold)
        for dy in (-33,33):bolt(42,y+dy,23,4.65)
def hinge():
    # Fixed end of the hinge & barrel.
    plate(12,0,15,19,100,14,8,3,gold)
    for dy in (-33,33):bolt(11.8,dy,22,6.9)
    disc(27,0,25,9,111,3,bronze,'y')
    for y in (-37,0,37):disc(27,y,26,9.8,35,2.2,gold,'y')
def keeper(x=370):
    plate(x,372,20,50,137,25,12,4,bronze)
    plate(x,371,33,49,135,13,12,4,gold)
    for y in (322,420):bolt(x,y,39,10)
    disc(x,372,46,34,47,5,gold,'x')
    for k in (-21,21):disc(x+k,372,46,34.5,4,1.7,bright,'x')
def sleeve():
    plate(269,372,36,59,86,17,12,5,bronze)
    disc(269,372,46,35,58,6,gold,'x')
    for k in (-26,26):disc(269+k,372,46,35.5,4,1.7,bright,'x')
def slider():
    disc(72,0,22,22,231,6,gold,'x')
    disc(-4,0,42,17,22,4,bronze)
    disc(-4,0,47,15,20,4,bright)
    ball(0,-1,71,41,red,1.21)
def pull():
    wire(0,0,0,[(-51,0,0),(-51,7,26),(-47,24,41),(-33,33,44),(0,35,45),(33,33,44),(47,24,41),(51,7,26),(51,0,0)],18,yellow)
    for x in [-51,51]:
        ball(x,1,20,18.3,yellow,1.31)
        bolt(x,1,48,8)
def key():
    disc(0,0,6,14,12,2,bronze)
    plate(-19,0,19,66,19,19,5,4,cobalt)
    for x in [-45,-29]:plate(x,-14,19,11,24,18,5,3.5,cobalt)
    ring(29,0,19,29,15,21,5,cobalt)

def group(name,fun,rect,shadow=None,px=3):
    if name not in sys.argv and 'all' not in sys.argv:return
    clear()
    if shadow is not None and os.getenv("CATCH"):catcher(shadow)
    fun()
    render(name,rect,px)
def studyDoor():
    doorframe()
    doorface()
    keeper()
    sleeve()
    def shifted(func,x,y,z,ang=0):
        old=set(s.objects)
        func()
        for o in set(s.objects)-old:
            o.matrix_world=Matrix.Translation((x,-y,z)) @ Matrix.Rotation(radians(-ang),4,'Z') @ Matrix.Translation(o.location) @ o.rotation_euler.to_matrix().to_4x4() @ Matrix.Diagonal((*o.scale,1))
    shifted(hinge,0,98,0)
    shifted(hinge,0,578,0)
    shifted(slider,195,372,28)
    shifted(pull,269,521,31)
    shifted(key,116,545,40,90)

group("doorstudy",studyDoor,(0,0,400,676),None,2)
group("doorframe",doorframe,(0,0,400,676),None,2.5)
group("leaf",doorface,(21,21,358,638),None,3)
group("hinge",hinge,(-5,-63,62,132),8)
group("keeper",keeper,(330,288,86,176),10)
group("sleeve",sleeve,(222,311,102,126),30)
group("bolt",slider,(-66,-67,283,156),0)
group("key",key,(-72,-49,150,106),0)
group("pull",pull,(-101,-43,212,138),-16)
def shifted(func,x,y,z,ang=0):
    old=set(s.objects)
    func()
    for o in set(s.objects)-old:
        o.matrix_world=Matrix.Translation((x,-y,z)) @ Matrix.Rotation(radians(-ang),4,'Z') @ Matrix.Translation(o.location) @ o.rotation_euler.to_matrix().to_4x4() @ Matrix.Diagonal((*o.scale,1))
def shape(x,y,z,coords,d,b,m):
    # Clockwise in design coordinates.
    pts=[(a,-v) for a,v in coords]
    if sum(a*f-c*v for (a,v),(c,f) in zip(pts,pts[1:]+pts[:1]))<0:pts.reverse()
    return slab(x,y,z,pts,d,b,m)
def bar(x,y,z,u,v,width,d,b,m):
    return twist(plate((x+u)/2,(y+v)/2,z,math.hypot(u-x,v-y)+width,width,d,width/2,b,m),math.degrees(math.atan2(v-y,u-x)))
def star(x,y,z,r,m):
    pts=[]
    for j in range(10):
        a=pi*j/5+pi/2
        rad=r if j%2==0 else r*.56
        pts.append((cos(a)*rad,sin(a)*rad))
    return slab(x,y,z,pts,r*.5,r*.135,m)

fire=mat('Cab window','FFC54A',0,.4,.1,.18,emission=2.1)
ivory=mat('Lamplight','FFF3B9',.04,.2,.26,.2,emission=2.6)
rust=mat('Oxblood','8D210F',.09,.33,.25,.39)
charcoal=mat('Gunmetal','323440',.5,.31,.2,.23)
blue=mat('Bluebell','1F80D0',.05,.33,.26,.46)
spruce=mat('Forest','18876C',.04,.35,.27,.39)
def engine():
    # Roof, window trim and boiler.
    plate(186,76,0,86,121,63,8,6,rust)
    plate(186,62,30,84,95,19,8,3,red)
    for x in (168,203):
        plate(x,60,40,32,50,5,13,2,rust)
        plate(x,60,43,28.5,47,4,12.5,1,gold)
        plate(x,60,45,24.5,43,3,11,1.4,fire)
        plate(x,81,49,30,5,6,2,1,bright)
        plate(x-6,56,47,3,26,2,1,.6,ivory)
    plate(186,21,41,104,13,22,5,4,rust)
    plate(186,13,40,110,16,19,7,5,red)
    plate(184,103,47,96,10,15,4,2,red)
    for x in (152,220):bolt(x,103,54,2.5)
    disc(105,84,8,34,129,6,red,'x')
    for x in (57,132):disc(x,84,8,35,6,1.7,gold,'x')
    disc(39,84,8,35,23,4,charcoal,'x')
    disc(27,84,8,32,8,2,black,'x')
    # Smokestack and steam dome.
    disc(60,49,12,21,13,4,black,'y')
    disc(60,38,12,15,38,4,charcoal,'y')
    disc(60,33,12,19,14,3,black,'y')
    disc(60,23,12,23,12,4,gold,'y')
    disc(60,18,12,23.9,4,1.6,bright,'y')
    disc(109,49,12,19,10,2.5,bronze,'y')
    ball(109,47,12,15,bright)
    disc(109,48,14,16,4,1.4,gold,'y')
    bolt(109,31,13,4)
    # Headlight and cowcatcher.
    disc(32,84,35,20,16,4,bronze)
    disc(32,84,43,18,13,3,bright)
    disc(32,84,50,13.8,6,2,gold)
    ball(32,84,54,11.2,ivory,.55)
    plate(132,126,11,221,17,27,5,4,black)
    plate(129,114,35,217,10,11,3.2,3,ribbon)
    plate(128,117,40,220,4,5,2,1.3,gold)
    shape(0,0,20,[(22,123),(50,123),(54,170),(1,170)],14,3,rust)
    for j in range(4):bar(23+j*8,125,32,5+j*15,170,7,10,2.7,red)
    plate(28,170,35,55,9,16,3,2.4,red)
    plate(25,121,38,46,10,12,4,2,red)
    disc(238,130,18,4,38,1.7,black,'x')
def wheel():
    disc(0,0,0,30,13,3,black)
    disc(0,0,7,26,5,2,bronze)
    disc(0,0,10,25,8,2,rust)
    ring(0,0,16,25,5,9,1.8,red)
    for j in range(4):
        twist(plate(0,0,15,44,5.5,7,2.5,1.8,red),j*45)
    disc(0,0,20,9,8,2,gold)
    disc(0,0,24,6,6,2,bright)
    disc(0,0,27,2,4,1,bronze)
def rod():
    plate(66,0,0,146,9,7,4,2,bronze)
    plate(66,0,3,140,7,6,3,2,gold)
    for x in [0,66,132]:
        disc(x,0,4,8,7,2,bright)
        bolt(x,0,8,4.5)
def coach(body,trim):
    plate(90,103,0,214,10,14,4,3,black)
    plate(90,89,6,180,93,21,10,5,body)
    plate(90,124,18,183,12,16,4,3,trim)
    plate(90,46,17,192,16,17,7,4,trim)
    plate(90,37,18,184,13,15,6,3,cream)
    for j in range(3):
        x=33+57*j
        plate(x,84,18,48,52,9,11,3,gold)
        plate(x,84,24,43,47,6,9,2,fire if j!=1 else umber)
        plate(x,108,28,53,6,8,3,2,bright)
    for x in [14,166]:bolt(x,124,26,4)
def locomotiveStudy():
    shifted(engine,0,0,0)
    for i in (66,132,198):shifted(wheel,i,151,50)
    shifted(rod,64,162,84)
    shifted(lambda:coach(blue,gold),260,25,0)
def track():
    for x in range(-20,440,37):
        twist(plate(x,332,3,24,30,19,4,3,walnut),-14)
    plate(200,327,14,416,14,14,3,3,bronze)
    plate(200,322,20,415,8,11,3,2.5,gold)
    for x in range(-20,440,37):bolt(x+3,328,25,3.4)

group('trainstudy',locomotiveStudy,(-6,-7,465,203),None,2.5)
group('engine',engine,(-4,0,264,184),None,3)
group('rod',rod,(-10,-10,152,20),None,3.5)
group('wheel',wheel,(-32,-32,64,64),None,3.5)
group('coachblue',lambda:coach(blue,gold),(-20,25,220,116))
group('coachgreen',lambda:coach(spruce,lemon),(-20,25,220,116))
group('track',track,(0,310,400,45))
def sign():
    plate(62,221,2,29,376,19,9,5,wood)
    plate(62,221,12,25,373,9,7,4,pine)
    for i,angle in enumerate([-36,36]):
        z=i*15+21
        twist(plate(62,80,z,131,26,14,5,3,cream),angle)
        for t in (-39,39):
            x=62+cos(radians(angle))*t
            y=80+sin(radians(angle))*t
            twist(plate(x,y,z+7,27,25.8,2,1.4,.9,ribbon),angle)
    bolt(62,80,44,9.8)
    plate(62,158,23,92,33,14,10,4,black)
    for x in (34,90):
        disc(x,158,33,29.6,23,4,black)
        disc(x,158,46,28,14,4,charcoal)
        ring(x,158,53,26,5,7,1.9,black)
    plate(62,416,18,106,32,30,9,5,wood)
    plate(62,370,33,73,84,31,12,5,bronze)
    plate(62,370,44,68,79,16,10,5,gold)
    for x in (38,86):
        for y in (343,397):bolt(x,y,53,4.5,-27)
def arm():
    plate(155,0,1,326,32,14,7,4,cream)
    for i in range(5):
        x=36+i*59
        shape(x,0,8.1,[(-8,-16),(22,-16),(8,16),(-22,16)],1.8,.7,ribbon)
    for x in (23,306):bolt(x,0,9,3.5)
def pivot():
    disc(0,0,1,26,14,4,bronze)
    disc(0,0,8,24,13,4,gold)
    ring(0,0,15,22,2.6,3,1.2,bright)
    bolt(0,0,16,12)
def lamp(m,em):
    disc(0,0,1,20.5,6,2,m)
    disc(0,0,4,18.5,5,2,m)
    for r,n in [(0,1),(5.2,6),(10.1,12),(14.5,18)]:
        for i in range(n):
            a=i*pi*2/n
            ball(cos(a)*r,sin(a)*r,6.35,1.93,em,.62)
    ring(0,0,6,21,1.9,3,1,m)
    ball(-9,-12,8,2.75,cream,.35)
redled=mat('Red lens','EC1705',.06,.21,.5,emission=.52)
lowred=mat('Unlit red','6C1B15',.06,.21,.5,.1)
greenled=mat('Green lens','18CC5A',.07,.2,.5,emission=.83)
lowgreen=mat('Unlit green','044034',.05,.25,.5,.13)
rdiode=mat('Red light','FF7460',.02,.19,.3,emission=2.8)
gdiode=mat('Green light','94FF60',.02,.19,.3,emission=3.0)
def console():
    plate(200,546,-10,397,255,29,32,10,black)
    plate(200,543,1,394,250,21,32,7,marine)
    rim(200,543,12,386,242,28,4,3,1.2,charcoal)
    for x in [25,375]:
        for y in [442,643]:bolt(x,y,13,9)
    plate(95,543,16,98,206,23,49,8,black)
    rim(95,541,25,96,205,48,17,18,5,marine)
    plate(95,541,21,63,174,10,31,4,ink)
    disc(269,542,15,99,17,5,black)
    disc(269,542,27,95,16,4,charcoal)
    disc(269,542,35,89,10,4,gold)
    disc(269,542,39,84,13,4,ink)
    for j in range(7):
        y=475+22*j
        length=12 if j%3==0 else 7
        plate(157,y,12,length,4,4,2,1,bronze)
        plate(157,y-1,14,length,2,2,1,.8,bright)
def bellcap():
    disc(0,6,0,78,26,9,rust)
    disc(0,0,14,78,21,9,red)
    ring(0,0,24,71,2.2,2,1,ribbon)
def bellmark():
    disc(0,28,3,11,8,2,pine)
    disc(0,-34,5,7,8,2,cream)
    shape(0,0,10,[(-36,22),(-35,14),(-27,9),(-24,1),(-23,-14),(-20,-23),(-13,-29),(-5,-32),(5,-32),(13,-29),(20,-23),(23,-14),(24,1),(27,9),(35,14),(36,22)],10,3,cream)
    plate(0,19,12,73,10,11,5,3,cream)
def knob():
    disc(0,0,0,24,16,4,bronze)
    ball(0,0,35,42,yellow,.9)
def lever():
    plate(0,0,1,29,110,20,13,5,bronze)
    plate(0,0,10,26,109,17,12,4,lemon)
    plate(-8,0,18,3,90,3,1,.7,yellow)
def fuzzy():
    m=mat('Wool','FFF4DE',0,.81,0,.36,'all')
    random.seed(153)
    for x,y,z,r in [(-12,1,0,15),(10,2,1,14),(0,4,1,13),(1,-6,5,17),(-20,-5,1,9),(16,5,1,10)]:
        o=ball(x,y,z,r,m)
        t=B.data.textures.new('Fleece',type='CLOUDS')
        t.noise_scale=3.3
        t.noise_depth=2
        dis=o.modifiers.new('Fuzz','DISPLACE')
        dis.texture=t
        dis.strength=2.55
def studySignal():
    sign()
    shifted(lambda:lamp(redled,rdiode),34,158,60)
    shifted(lambda:lamp(lowgreen,lowgreen),90,158,60)
    shifted(arm,62,370,68)
    shifted(pivot,62,370,89)
    shifted(console,0,0,110)
    shifted(lever,95,566,148)
    shifted(knob,95,602,167)
    shifted(bellcap,269,538,169)
    shifted(bellmark,269,538,195)
group('signalstudy',studySignal,(0,0,400,676),None,1.4)
group('signal',sign,(0,20,127,413))
group('arm',arm,(-10,-19,332,38))
group('pivot',pivot,(-28,-28,56,56))
group('stop',lambda:lamp(redled,rdiode),(-22,-22,44,44))
group('go',lambda:lamp(greenled,gdiode),(-22,-22,44,44))
group('redoff',lambda:lamp(lowred,lowred),(-22,-22,44,44))
group('greenoff',lambda:lamp(lowgreen,lowgreen),(-22,-22,44,44))
group('console',console,(0,412,400,264))
group('bellcap',bellcap,(-80,-80,160,168))
group('bellmark',bellmark,(-38,-43,76,85))
group('knob',knob,(-44,-44,88,88))
group('lever',lever,(-17,-56,34,112))
group('puff',fuzzy,(-32,-27,64,54))
group('star',lambda:star(0,0,0,26,bright),(-28,-28,56,56))

def trackbar(x,y,u,v,col):
    bar(x,y+3,7,u,v+3,25,19,4,walnut)
    bar(x,y,19,u,v,24,13,4,col)
    bar(x,y-8,24,u,v-8,4,5,1.4,cream)
    for a,b in [(x,y),(u,v)]:
        bolt(a,b+1,26,6,-35)
def runway():
    plate(200,338,-28,398,674,32,36,12,brown)
    plate(200,338,-18,396,670,26,36,9,wood)
    plate(200,338,-9,372,646,15,30,5,walnut)
    plate(200,336,-6,363,638,13,26,5,pine)
    rim(200,338,-1,394,668,34,13,12,4,lemon)
    for x in (18,382):
        for y in (19,657):bolt(x,y,5.9,4.8,38)
    # Curved guides contain each drop.
    for x,y,sg in [(372,262,1),(28,420,-1)]:
        wire(x,y,10,[(-sg*7,-56,0),(0,-39,0),(0,15,0),(-sg*3,42,0),(-sg*20,62,0)],10,lemon)
        wire(x,y,19,[(-sg*7,-56,0),(0,-39,0),(0,15,0),(-sg*3,42,0),(-sg*20,62,0)],4,gold)
        for u,v in [(-sg*7,-56),(-sg*20,62)]:
            ball(x+u,y+v,11,10,lemon)
            bolt(x+u,y+v,21,5)
    trackbar(48,171,303,235,turq)
    trackbar(350,330,94,397,blue)
    trackbar(50,488,302,551,turq)
    # Recess housing on top and four sockets in the palette.
    plate(224,81,6,219,92,19,34,8,walnut)
    plate(224,78,17,217,89,18,34,6,bronze)
    plate(224,78,24,207,80,12,31,4,umber)
    plate(144,598,6,234,87,26,40,8,petrol)
    plate(144,594,19,234,83,20,40,9,jade)
    for x in [63,117,171,225]:
        disc(x,594,29,25,5,2,petrol)
        disc(x,594,32,23,4,1.8,ink)
    # Feed mechanism.
    plate(63,82,2,63,95,18,20,6,walnut)
    plate(63,82,10,56,92,14,17,4,umber)
    plate(63,80,15,48,92,12,17,4,ink)
    # Pivot mounts
    disc(291,156,8,25,17,4,bronze)
    disc(291,156,16,23,12,3,gold)
    disc(198,287,7,33,16,5,bronze)
    disc(198,287,15,27,15,4,gold)
    for j,x in enumerate([126,202,278]):
        y=424+18*j
        bar(x,400-(j*17),12,x,y,8,9,3,bronze)
        bolt(x,400-j*17,18,5)
        disc(x,y,19,11,9,3,gold)
def feed():
    for x in [40,86]:
        plate(x,78,8,9,91,13,4,2,gold)
        plate(x-1,78,15,3,87,3,1,.6,bright)
    for y in [36,121]:
        plate(63,y,18,66,15,17,5,4,bronze)
        plate(63,y-2,24,65,13,12,5,3,gold)
        for x in [40,86]:bolt(x,y-1,32,3.8)
def launch():
    plate(0,5,1,200,72,18,28,7,rust)
    plate(0,0,13,200,70,21,27,7,red)
    disc(-42,0,25,25,7,2,bronze)
    disc(-42,0,29,22,5,2,umber)
    shape(35,0,28,[(-6,-24),(6,-24),(6,5),(19,-7),(27,1),(0,26),(-27,1),(-19,-7),(-6,5)],11,2.6,cream)
def cup():
    shape(0,0,0,[(-50,-15),(50,-15),(41,36),(33,42),(-33,42),(-41,36)],31,8,cobalt)
    plate(0,-16,15,111,19,17,8,4,bronze)
    plate(0,-18,21,110,16,16,7,4,gold)
    plate(0,39,14,75,10,13,5,2,blue)
    star(0,14,23,22,yellow)
def gate():
    plate(0,24,0,18,78,14,9,4,ribbon)
    plate(0,24,8,13,74,10,6,4,red)
    plate(0,50,13,14,8,3,2,1,cream)
    disc(0,0,11,22,16,3,gold)
def paddle():
    for i,m in enumerate([red,lemon,emerald,blue,red,lemon,emerald,blue]):
        a=i*45
        x=39*sin(radians(a));y=-39*cos(radians(a))
        twist(plate(x,y,0,24,55,16,11,4,walnut),a)
        twist(plate(x,y,9,23,55,17,10,5,m),a)
        x=55*sin(radians(a));y=-55*cos(radians(a))
        twist(plate(x,y,17,18,4,2,2,.9,cream),a)
    disc(0,0,18,27,13,4,bronze)
    disc(0,0,27,24,12,4,gold)
def bell(m):
    bolt(0,0,0,8.7)
    disc(0,10,1,3,17,1,gold,'y')
    ball(0,37,1,7,bright)
    ball(0,26,0,17,m,.89)
    disc(0,31,0,17,11,2,m,'y')
    disc(0,35,0,21,7,2.7,bright,'y')
    disc(0,11,0,8,4,1.2,gold,'y')
def marble(m):
    ball(0,0,0,18,m)
    # Small ivory inlays mark rotation; the lighting on top stays fixed.
def studyMarbles():
    runway()
    for i in range(4):shifted(lambda:marble([red,blue,emerald,yellow][i]),63+i*54,594,48)
    for i in range(3):shifted(lambda:marble([blue,red,emerald][i]),63,46+i*34,42)
    shifted(feed,0,0,62)
    shifted(launch,224,74,37)
    shifted(lambda:marble(red),182,74,74)
    shifted(paddle,198,287,35)
    shifted(pivot,198,287,77)
    shifted(gate,291,156,31)
    shifted(lambda:marble(red),291,156,67)
    for i,m in enumerate([red,blue,emerald]):
        shifted(lambda:bell(m),126+i*76,424+i*18,31)
    shifted(cup,330,592,16)
    for j in range(4):
        x=262-38*j
        shifted(lambda:marble([red,emerald,yellow,blue][j]),x,145+(x-61)/4,42)
group('marblestudy',studyMarbles,(0,0,400,676),None,1.6)
group('runway',runway,(0,0,400,676),None,2.75)
group('chute',feed,(28,25,70,109))
group('drop',launch,(-102,-37,204,80))
group('cup',cup,(-58,-30,116,78))
group('gate',gate,(-24,-24,48,90))
group('paddle',paddle,(-69,-69,138,138))
for name,m in [('red',red),('blue',blue),('green',emerald),('yellow',yellow)]:
    group(name+'ball',lambda:marble(m),(-19,-19,38,38),None,4)
    if name!='yellow':group(name+'bell',lambda:bell(m),(-23,-12,46,58),None,3)

oak=mat('Smoked oak','613925',.015,.5,.12,.66)
tobacco=mat('Sandalwood','89512D',.015,.43,.18,.73)
goldplate=mat('Wheat','F3AF35',.225,.32,.24,.38)
navy=mat('Seawater','164550',.05,.36,.25,.41)
lightgreen=mat('Apple','95F65A',.02,.27,.2,.32,emission=.34)
def deck():
    plate(220,510,-60,500,1080,36,15,7,oak)
    plate(220,510,-25,438,1018,37,24,6,tobacco)
    # Oiled wood joint, visible on large displays.
    for x in [2,438]:
        plate(x,510,-4,4,1008,12,2,1,oak)
def button(active):
    plate(0,0,2,91,83,15,30,6,umber)
    plate(0,-1,8,88,80,15,28,5,bronze if active else oak)
    plate(0,-4,14,83,75,12,25,5,yellow if active else charcoal)
    plate(0,-5,19,78,70,14,23,5,goldplate if active else marine)
    if active:rim(0,-5,26,78,70,23,5,4,1.8,bright)
def cog():
    disc(0,0,0,30,10,4,umber)
    disc(0,0,6,28,12,4,bronze)
    disc(0,0,13,25,10,3,oak)
    pts=[]
    for j in range(8):
        for i,r in [(0,16),(9,16),(12,21),(28,21),(32,16)]:
            a=radians(i+45*j)
            pts.append((cos(a)*r,sin(a)*r))
    cut(slab(0,0,20,pts,8,1.4,gold),disc(0,0,18,8,20,0,None))
    disc(0,0,21,6,3,1,umber)
def status(locked):
    disc(0,0,0,18,8,3,bronze)
    disc(0,0,4,16,6,2,petrol)
    disc(0,0,8,14,3,1,navy)
    col=cream if locked else lightgreen
    dx=0 if locked else 8
    wire(dx,-2,11,[(-5,4),(-5,-3),(0,-7),(5,-3),(5,2)],1.9,col)
    plate(0,4,12,17,11,5,3,1,col)
    disc(0,3,15,2.2,3,1,bronze)
def railframe():
    rim(200,338,-7,398,674,33,25,10,4,marine)
    rim(200,338,5,383,660,28,10,4,1.8,gold)
def moon():
    cut(disc(0,0,0,74,24,6,cream),disc(29,-27,0,62,90,1,None))
def tabstudy():
    deck()
    shifted(lambda:button(True),60,80,0)
    shifted(lambda:button(False),160,80,0)
    shifted(lambda:button(False),260,80,0)
    shifted(cog,350,80,0)

group('tabstudy',tabstudy,(19,0,400,150),None,2)
group('walnut',deck,(0,0,440,1020),None,2)
group('active',lambda:button(True),(-47,-44,94,88))
group('idle',lambda:button(False),(-47,-44,94,88))
group('cog',cog,(-32,-32,64,64))
group('stud',lambda:bolt(0,0,0,9,-33),(-12,-12,24,24))
group('locked',lambda:status(True),(-20,-20,40,40))
group('unlocked',lambda:status(False),(-20,-20,40,40))
group('trim',railframe,(0,0,400,676),None,2.5)
group('moon',moon,(-80,-80,160,160))
