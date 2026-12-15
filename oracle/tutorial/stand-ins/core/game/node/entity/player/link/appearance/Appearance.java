// Recording stand-in for the player's Appearance: isMale and getGender recorded "appearanceMale"/"gender" and answered
// from the case's "male" (default true; the gender follows a setGender or changeGender); changeGender, setGender and
// sync recorded with the gender's name; getAppearanceCache (unrecorded) the original's seven body parts.
package core.game.node.entity.player.link.appearance;
import oracle.Rec;
public class Appearance {
 final int oid;private Boolean male;private final BodyPart[] cache=new BodyPart[7];
 public Appearance(int oid){this.oid=oid;for(int i=0;i<cache.length;i++)cache[i]=new BodyPart(oid,i);}
 boolean male(){return male==null?!Boolean.FALSE.equals(oracle.Oracle.worldValue("male")):male;}
 public boolean isMale(){Rec.emit("appearanceMale",oid);return male();}
 public Gender getGender(){Rec.emit("gender",oid);return male()?Gender.MALE:Gender.FEMALE;}
 public void changeGender(Gender g){Rec.emit("changeGender",oid,g==null?null:g.name());male=g==Gender.MALE;}
 public void setGender(Gender g){Rec.emit("setGender",oid,g==null?null:g.name());male=g==Gender.MALE;}
 public BodyPart[] getAppearanceCache(){return cache;}
 public void sync(){Rec.emit("appearanceSync",oid);}
}
