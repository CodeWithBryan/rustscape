 /** The case world's text {@code key}: {@code fail} when absent, null when null. */
 public static String worldText(String key,String fail){return world.containsKey(key)?text(world.get(key)):fail;}
