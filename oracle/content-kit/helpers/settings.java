 /** GameWorld.settings: absent "settings" is the default world; a null "settings" is no settings. */
 public static core.game.world.GameWorld.Settings settings(){if(world.containsKey("settings")&&world.get("settings")==null)return null;Object n=world.get("serverName");return new core.game.world.GameWorld.Settings(n==null?"2009scape":text(n));}
