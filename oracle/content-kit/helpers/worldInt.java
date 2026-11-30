 /** The case world's integer {@code key}, or {@code fail} when absent. */
 public static int worldInt(String key,int fail){Object v=world.get(key);return v==null?fail:Rec.n(v);}
