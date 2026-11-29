// Recording stand-in for IronmanManager: the mode starts as the case's world `ironman` (an IronmanMode name,
// default NONE; null for a null mode). isIronman() keeps the original's body (`mode != IronmanMode.NONE`) after
// recording its call; getMode/setMode record theirs. Not a port of IronmanManager.
package core.game.node.entity.player.link;
import oracle.Rec;
public class IronmanManager {
 final int oid;private IronmanMode mode;
 public IronmanManager(int oid){this.oid=oid;String m=oracle.Oracle.worldText("ironman","NONE");mode=m==null?null:IronmanMode.valueOf(m);}
 public boolean isIronman(){Rec.emit("isIronman",oid);return mode != IronmanMode.NONE;}
 public IronmanMode getMode(){Rec.emit("ironmanMode",oid);return mode;}
 public void setMode(IronmanMode mode){Rec.emit("setIronmanMode",oid,mode==null?null:mode.name());this.mode=mode;}
}
