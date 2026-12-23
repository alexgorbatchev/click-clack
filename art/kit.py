import bpy as B, math, random, os, sys, time
from math import pi, cos, sin, radians, sqrt
from mathutils import Vector, Matrix, Euler
from pathlib import Path
output = Path(os.getenv("ART_OUT",".tmp/art")).resolve()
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
rig=B.data.objects.new('Rig',None)
s.collection.objects.link(rig)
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
    l.parent=rig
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

def group(name,fun,rect,shadow=None,px=3):
    if name not in sys.argv and 'all' not in sys.argv:return
    clear()
    fun()
    render(name,rect,px)
