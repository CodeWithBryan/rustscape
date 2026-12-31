// Scorpion Catcher's Skills: the quest kit's (below), plus getStaticLevels (the Kotlin `skills.staticLevels`
// ScorpionCatcher's journal reads), recorded as "staticLevels" and answered from the case's "levels" (1 where absent).
// The quest kit's Skills: the content kit's, plus getPrayerPoints and decrementPrayerPoints (CaveMonk), addExperience recorded as "addExperience" (common-verbs' name), and
// a level the case does not give is an error (IllegalStateException), not 1: a quest port's case states every level
// its path reads.
// Recording stand-in for the Skills a content port reads: the skill constants as the pinned source declares them
// (compile-time constants, inlined by javac as against the original); getStaticLevel, recorded as "staticLevel" and
// answered from the case's "levels" (skill index -> level); getLevel, recorded as "skillLevel" with
// the player's oid and answered from the case's "skills"; getMasteredSkills, recorded as
// "masteredSkills" and answered from "mastered" (0 when absent). Not a port of Skills.
package core.game.node.entity.skill;
import oracle.Rec;
public class Skills {
 /* ORIGINAL_LINE core/game/node/entity/skill/Skills.java :: public static final int ATTACK = 0, */
 final int oid;public Skills(int oid){this.oid=oid;}
 public int getStaticLevel(int skill){Rec.emit("staticLevel",skill);return level("levels",skill);}
 public int getLevel(int skill){Rec.emit("skillLevel",oid,skill);return level("skills",skill);}
 public static int level(String map,int skill){Object v=oracle.Oracle.mapValue(map,String.valueOf(skill));if(v==null)throw new IllegalStateException("the case has no "+map+"["+skill+"]");return Rec.n(v);}
 public void addExperience(int skill,double amount){Rec.emit("addExperience",oid,skill,amount);}
 /** getPrayerPoints(): recorded "prayerPoints", answered from the case's "prayerPoints" (required). */
 public double getPrayerPoints(){Rec.emit("prayerPoints",oid);Object v=oracle.Oracle.worldValue("prayerPoints");if(v==null)throw new IllegalStateException("the case has no prayerPoints");return ((Number)v).doubleValue();}
 /** decrementPrayerPoints(amount): recorded "decrementPrayerPoints" with the amount. */
 public void decrementPrayerPoints(double amount){Rec.emit("decrementPrayerPoints",oid,amount);}
 public int[] getStaticLevels(){Rec.emit("staticLevels",oid);int[] l=new int[24];for(int i=0;i<24;i++){Object v=oracle.Oracle.mapValue("levels",String.valueOf(i));l[i]=v==null?1:Rec.n(v);}return l;}
 public int getMasteredSkills(){Rec.emit("masteredSkills",oid);return oracle.Oracle.worldInt("mastered",0);}
}
