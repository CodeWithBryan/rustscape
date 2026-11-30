 /** One argument of `openArgs` (DialogueInterpreter.open(id, args...)): JSON true/false, an integer, a string or null
  * as itself (a fraction is refused), {"npc": i} the case world's NPC i (out of range: the IndexOutOfBoundsException
  * of npcs.get, before open), {"item": [id, amount]} a new Item (recorded as newItem). */
 static Object openArg(Object v){if(v==null||v instanceof Boolean)return v;if(v instanceof Double)throw new AssertionError("openArgs: integers only, not "+v);if(v instanceof Number)return Rec.n(v);if(v instanceof String)return v;
  Map m=(Map)v;if(m.containsKey("npc"))return npcs.get(Rec.n(m.get("npc")));
  if(m.containsKey("item")){List i=(List)m.get("item");return new core.game.node.item.Item(Rec.n(i.get(0)),Rec.n(i.get(1)));}
  throw new AssertionError("openArgs argument "+v);}
