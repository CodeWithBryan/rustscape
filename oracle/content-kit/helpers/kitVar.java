 /** ContentAPI's varps and varbits in a case: what the run set, else the case's "varps" or "varbits" map (an id
  *  the map does not list is 0; a case without the map fails the read). */
 static Object varWorld;static Map<String,Integer> vars;
 static void varState(){if(varWorld!=world){varWorld=world;vars=new HashMap<>();}}
 public static int kitVar(String kind,int id){varState();Integer set=vars.get(kind+":"+id);if(set!=null)return set;
  Object m=world.get(kind);if(!(m instanceof Map))throw new IllegalStateException("the case gives no "+kind);
  Object v=((Map)m).get(String.valueOf(id));return v==null?0:Rec.n(v);}
 public static void setKitVar(String kind,int id,int value){varState();vars.put(kind+":"+id,value);}
