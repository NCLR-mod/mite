"""Bake the original 64x32 humanoid and B0.3.13 authored ancient dragon cuboids."""
import math
import re
def part(pos=(0,0,0),rot=(0,0,0),scale=1):
    return {'pose':[*(round(x,6) for x in pos),*rot,scale,scale,scale],'polygons':[],'children':{}}
def box(p,u,v,x,y,z,w,h,d,tw,th,inflate=0,mirror=False):
    a,b,c=x-inflate,y-inflate,z-inflate
    X,Y,Z=x+w+inflate,y+h+inflate,z+d+inflate
    if mirror:a,X=X,a
    vtx=[(a,b,c),(X,b,c),(X,Y,c),(a,Y,c),(a,b,Z),(X,b,Z),(X,Y,Z),(a,Y,Z)]
    for indices,x0,y0,x1,y1 in [
        ((5,1,2,6),u+d+w,v+d,u+d+w+d,v+d+h),
        ((0,4,7,3),u,v+d,u+d,v+d+h),
        ((5,4,0,1),u+d,v,u+d+w,v+d),
        ((2,3,7,6),u+d+w,v+d,u+d+w+w,v),
        ((1,0,3,2),u+d,v+d,u+d+w,v+d+h),
        ((4,5,6,7),u+d+w+d,v+d,u+d+w+d+w,v+d+h)]:
        q=[[*vtx[i],U/tw,V/th] for i,(U,V) in zip(indices,[(x1,y0),(x0,y0),(x0,y1),(x1,y1)])]
        p['polygons'].append(q[::-1] if mirror else q)

def humanoid():
    root=part()
    for name,pos,mirror,args in [
        ('head',(0,0,0),False,(0,0,-4,-8,-4,8,8,8)),
        ('body',(0,0,0),False,(16,16,-4,0,-2,8,12,4)),
        ('right_arm',(-5,2,0),False,(40,16,-3,-2,-2,4,12,4)),
        ('left_arm',(5,2,0),True,(40,16,-1,-2,-2,4,12,4)),
        ('right_leg',(-1.9,12,0),False,(0,16,-2,0,-2,4,12,4)),
        ('left_leg',(1.9,12,0),True,(0,16,-2,0,-2,4,12,4)),
    ]:
        node=part(pos)
        box(node,*args,64,32,mirror=mirror)
        root['children'][name]=node
    return root

def ancient_dragon(source):
    # Coordinates are in Java model pixels; render scales 13.5x from foot pivot.
    construct=source.split('public ModelAncientDragon() {',1)[1].split('@Override',1)[0]
    nums=lambda value:[float(n.strip().rstrip('fF')) for n in value.split(',')]
    nodes={}
    for name,xyz in re.findall(r'(\w+)\.a\(([-\d., Ff]+)\);',construct):
        nodes[name]=part(nums(xyz))
    for name,xyz in re.findall(r'setRotationAngle\((\w+),\s*([-\d., Ff]+)\);',construct):
        nodes[name]['pose'][3:6]=nums(xyz)
    for name,params in re.findall(r'(\w+)\.l\.add\(new bcp\(\w+,\s*([-\d., Ff]+)\)\);',construct):
        u,v,x,y,z,w,h,d,inflate=nums(params)
        box(nodes[name],u,v,x,y,z,w,h,d,128,128,inflate)
    children=set()
    for parent,child in re.findall(r'(\w+)\.a\((\w+)\);',construct):
        if parent in nodes and child in nodes:
            nodes[parent]['children'][child]=nodes[child]
            children.add(child)
    assert len(nodes)==49,(len(nodes),list(nodes))
    pivot=part((0,24,0),scale=13.5/2.25)
    for name,node in nodes.items():
        if name in children:continue
        node['pose'][1]-=24
        pivot['children'][name]=node
    root=part()
    root['children']['original_hierarchy']=pivot
    return root

def bat_r196():
    """R196 baz (ModelBat) cuboids, 64x64 texture and true nested wing pivots."""
    root=part((0,24,0))
    pivot=part((0,-8,0),scale=.55)
    root['children']['r196_bat']=pivot
    head=part();body=part()
    pivot['children'].update({'r196_head':head,'r196_body':body})
    for args,mirror in [
        ((0,0,-3,-3,-3,6,6,6),False),
        ((24,0,-4,-6,-2,3,4,1),False),
        ((24,0,1,-6,-2,3,4,1),True)]:
        box(head,*args,64,64,mirror=mirror)
    box(body,0,16,-3,4,-3,6,12,6,64,64)
    box(body,0,34,-5,16,0,10,6,1,64,64)
    right,left=part(),part()
    body['children'].update({'r196_right_wing':right,'r196_left_wing':left})
    box(right,42,0,-12,1,1.5,10,16,1,64,64)
    box(left,42,0,2,1,1.5,10,16,1,64,64,mirror=True)
    rt,lt=part((-12,1,1.5)),part((12,1,1.5))
    right['children']['r196_right_tip']=rt
    left['children']['r196_left_tip']=lt
    box(rt,24,16,-8,1,0,8,12,1,64,64)
    box(lt,24,16,0,1,0,8,12,1,64,64,mirror=True)
    return root


def fire_elemental():
    """R196's invisible body displays fire, not a humanoid skin."""
    root=part((0,24,0))
    for index,(bottom,width,height) in enumerate([(0,10,17),(-8,8,16),(-15,6,13)]):
        band=part()
        y=bottom-height
        for points in [((-width,0),(width,0)),((0,width),(0,-width))]:
            (ax,az),(bx,bz)=points
            q=[[ax,y,az,0,0],[bx,y,bz,1,0],[bx,bottom,bz,1,1],[ax,bottom,az,0,1]]
            band['polygons'].extend([q,q[::-1]])
        root['children'][f'flame_{index}']=band
    return root
