// Recording stand-in for the player's CommunicationInfo: setCurrentClan(name), recorded "currentClan".
package core.game.system.communication;
import oracle.Rec;
public class CommunicationInfo {
 final int oid;public CommunicationInfo(int oid){this.oid=oid;}
 public String getCurrentClan(){Rec.emit("getCurrentClan",oid);return null;}
 public void setCurrentClan(String name){Rec.emit("currentClan",oid,name);}
}
