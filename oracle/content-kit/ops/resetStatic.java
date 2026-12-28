   case"resetStatic":{java.lang.reflect.Field f=Class.forName((String)a.get("class")).getDeclaredField((String)a.get("field"));f.setAccessible(true);f.set(null,null);return null;}
