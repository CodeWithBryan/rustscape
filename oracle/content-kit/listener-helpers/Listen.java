 /** The listener kit's harness registry (oracle/content-kit/listener.py): the handlers the recording InteractionListeners
  * stores, by the original's keys, and the per-case scenery nodes; rebuilt when the case world changes. The lookups are
  * the harness's, not recorded: `on` is get(id, type, option) ?: get(option, type); `use` is get(used, with, type)
  * (useWith, then useAnyWith); `dest` is getOverride(type, id, option) ?: (type, id) ?: (type, option lowercased), as
  * InteractionListeners.run asks. A case node is ["npc", i], ["scenery", i] (the world's "scenery" [id, x, y, z]),
  * ["item", i] or ["player"]. */
 public static final class Listen {
  static Object world;static Map<String,Object> on,use,dest;static Map<Object,String> labels;static List<core.game.node.scenery.Scenery> scenery;
  static void state(){if(world==Oracle.world)return;world=Oracle.world;on=new HashMap<>();use=new HashMap<>();dest=new HashMap<>();labels=new IdentityHashMap<>();
   scenery=new ArrayList<>();for(Object o:(List)Oracle.world.getOrDefault("scenery",Collections.emptyList())){List s=(List)o;scenery.add(new core.game.node.scenery.Scenery(scenery.size(),Rec.n(s.get(0)),Rec.n(s.get(1)),Rec.n(s.get(2)),Rec.n(s.get(3))));}}
  /** A handler's label: "L<n>", n the order of the function object's first registration. */
  public static String label(Object f){state();String l=labels.get(f);if(l==null){l="L"+labels.size();labels.put(f,l);}return l;}
  /** The original's lowercasing (String.toLowerCase(), the default locale: en-US for the oracle). */
  public static String lower(String s){return s.toLowerCase();}
  public static void on(String key,Object f){state();on.put(key,f);}
  public static void use(String key,Object f){state();use.put(key,f);}
  public static void dest(String key,Object f){state();dest.put(key,f);}
  static kotlin.jvm.functions.Function2 on(int type,int id,String option){state();Object f=on.get(id+":"+type+":"+lower(option));if(f==null)f=on.get(type+":"+lower(option));return (kotlin.jvm.functions.Function2)f;}
  /** The case world's scenery node at a location, or null (the recording getScenery's answer). */
  public static core.game.node.scenery.Scenery sceneryAt(int x,int y,int z){state();for(core.game.node.scenery.Scenery s:scenery)if(s.x==x&&s.y==y&&s.z==z)return s;return null;}
  /** `on`'s lookup, for the recording InteractionListeners' run. */
  public static kotlin.jvm.functions.Function2 find(int type,int id,String option){return on(type,id,option);}
  static kotlin.jvm.functions.Function3 use(int used,int with,int type){state();Object f=use.get(used+":"+with+":"+type);if(f==null)f=use.get(with+":"+type);return (kotlin.jvm.functions.Function3)f;}
  static kotlin.jvm.functions.Function2 equip(int id,boolean equip){state();return (kotlin.jvm.functions.Function2)on.get((equip?"equip:":"unequip:")+id);}
  static kotlin.jvm.functions.Function2 dest(int type,int id,String option){state();Object f=dest.get(type+":"+id+":"+lower(option));if(f==null)f=dest.get(type+":"+id);if(f==null)f=dest.get(type+":"+lower(option));return (kotlin.jvm.functions.Function2)f;}
  static core.game.node.Node node(List spec){state();String k=(String)spec.get(0);
   switch(k){case"npc":return Oracle.npcs.get(Rec.n(spec.get(1)));case"scenery":return scenery.get(Rec.n(spec.get(1)));
    case"item":return core.game.node.item.Item.all.get(Rec.n(spec.get(1)));case"player":return Oracle.player;default:throw new AssertionError(spec);}}
 }
