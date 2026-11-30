   case"register":{Object p=Class.forName((String)a.get("class")).getDeclaredConstructor().newInstance();((DialoguePlugin)p).init();return null;}
