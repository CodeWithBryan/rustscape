 /** The kit stand-ins' per-world state (room, draws, ground items), rebuilt when the case world changes. */
 static Object kitWorld;static long room;static int drawn;static List<core.game.node.item.GroundItem> ground;
 static void kitState(){if(kitWorld==world)return;kitWorld=world;drawn=0;Object r=world.get("room");room=r==null?Long.MAX_VALUE:((Number)r).longValue();
  ground=new ArrayList<>();Player other=null;
  for(Object o:(List)world.getOrDefault("ground",Collections.emptyList())){List g=(List)o;Object d=g.get(5);Player dropper=null;
   if("self".equals(d))dropper=player;else if("other".equals(d)){if(other==null)other=new Player(1);dropper=other;}
   ground.add(new core.game.node.item.GroundItem(ground.size(),Rec.n(g.get(0)),Rec.n(g.get(1)),Rec.n(g.get(2)),Rec.n(g.get(3)),Boolean.TRUE.equals(g.get(4)),dropper));}}
