// Harness actions oracle/content-kit/dialogue.py splices into the dialogue-dsl Oracle.act
// (before its default branch) and helpers it adds to the Oracle class. Not compiled on its own.
//// actions
   case"register":{Object p=Class.forName((String)a.get("class")).getDeclaredConstructor().newInstance();((DialoguePlugin)p).init();return null;}
   case"openId":{NPC n=npc(a);int key=Rec.n(a.get("key"));return n==null?interp.open(key):interp.open(key,n);}
   case"registerOption":{Object p=Class.forName((String)a.get("class")).getDeclaredConstructor().newInstance();((core.plugin.Plugin)p).newInstance(null);return null;}
   case"option":{NPC n=npc(a);String name=(String)a.get("option");Object h=NPCDefinition.raw(n.rawId).handlerMap.get("option:"+name);if(h==null)return "none";return ((core.game.interaction.OptionHandler)h).handle(player,n,name);}
//// helpers
 /** A value of the case's world (null when absent). */
 public static Object worldValue(String key){return world.get(key);}
 /** A value of a map of the case's world (null when absent). */
 public static Object mapValue(String map,String key){Object m=world.get(map);return m instanceof Map?((Map)m).get(key):null;}
 /** The case's world object: per-world state of the kit's stand-ins is rebuilt when it changes. */
 public static Object worldObject(){return world;}
 static Object kitWorld;static long room;static int drawn;static List<core.game.node.item.GroundItem> ground;
 static void kitState(){if(kitWorld==world)return;kitWorld=world;drawn=0;Object r=world.get("room");room=r==null?Long.MAX_VALUE:((Number)r).longValue();
  ground=new ArrayList<>();Player other=null;
  for(Object o:(List)world.getOrDefault("ground",Collections.emptyList())){List g=(List)o;Object d=g.get(5);Player dropper=null;
   if("self".equals(d))dropper=player;else if("other".equals(d)){if(other==null)other=new Player(1);dropper=other;}
   ground.add(new core.game.node.item.GroundItem(ground.size(),Rec.n(g.get(0)),Rec.n(g.get(1)),Rec.n(g.get(2)),Rec.n(g.get(3)),Boolean.TRUE.equals(g.get(4)),dropper));}}
 /** Container.add: one successful add of the case's "room" (unlimited when absent). */
 public static boolean takeRoom(){kitState();if(room<=0)return false;room--;return true;}
 /** RandomFunction.RANDOM.nextInt: the next of the case's "draws" (0 once they are used up). */
 public static int draw(){kitState();List d=(List)world.getOrDefault("draws",Collections.emptyList());return drawn<d.size()?Rec.n(d.get(drawn++)):0;}
 /** The case's ground items ("ground": [id, x, y, z, uidMatches, dropper]). */
 public static List<core.game.node.item.GroundItem> ground(){kitState();return ground;}
 /** GameWorld.settings: absent "settings" is the default world; a null "settings" is no settings. */
 public static core.game.world.GameWorld.Settings settings(){if(world.containsKey("settings")&&world.get("settings")==null)return null;Object n=world.get("serverName");return new core.game.world.GameWorld.Settings(n==null?"2009scape":text(n));}
 /** The case world's boolean {@code key} (absent: false). */
 public static boolean worldFlag(String key){return Boolean.TRUE.equals(world.get(key));}
 /** The case world's integer {@code key}, or {@code fail} when absent. */
 public static int worldInt(String key,int fail){Object v=world.get(key);return v==null?fail:Rec.n(v);}
 /** The integer at {@code key} of the case world's map {@code map}, or {@code fail} when absent. */
 public static int worldMapInt(String map,String key,int fail){Map m=(Map)world.getOrDefault(map,Collections.emptyMap());Object v=m.get(key);return v==null?fail:Rec.n(v);}
 /** The case world's text {@code key}: {@code fail} when absent, null when null. */
 public static String worldText(String key,String fail){return world.containsKey(key)?text(world.get(key)):fail;}
