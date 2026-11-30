 /** A value of a map of the case's world (null when absent). */
 public static Object mapValue(String map,String key){Object m=world.get(map);return m instanceof Map?((Map)m).get(key):null;}
