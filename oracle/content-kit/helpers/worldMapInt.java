 /** The integer at {@code key} of the case world's map {@code map}, or {@code fail} when absent. */
 public static int worldMapInt(String map,String key,int fail){Map m=(Map)world.getOrDefault(map,Collections.emptyMap());Object v=m.get(key);return v==null?fail:Rec.n(v);}
