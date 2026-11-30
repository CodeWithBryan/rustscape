// The quest kit's Skills: the content kit's, plus addExperience recorded as "addExperience" (common-verbs' name).
// Recording stand-in for the Skills a content port reads: the skill constants as the pinned source declares them
// (compile-time constants, inlined by javac as against the original); getStaticLevel, recorded as "staticLevel" and
// answered from the case's "levels" (skill index -> level; 1 when absent); getLevel, recorded as "skillLevel" with
// the player's oid and answered from the case's "skills" (1 when absent); getMasteredSkills, recorded as
// "masteredSkills" and answered from "mastered" (0 when absent). Not a port of Skills.
package core.game.node.entity.skill;
import oracle.Rec;
public class Skills {
 /* ORIGINAL_LINE core/game/node/entity/skill/Skills.java :: public static final int ATTACK = 0, */
 final int oid;public Skills(int oid){this.oid=oid;}
 public int getStaticLevel(int skill){Rec.emit("staticLevel",skill);Object v=oracle.Oracle.mapValue("levels",String.valueOf(skill));return v==null?1:Rec.n(v);}
 public int getLevel(int skill){Rec.emit("skillLevel",oid,skill);return oracle.Oracle.worldMapInt("skills",String.valueOf(skill),1);}
 public void addExperience(int skill,double amount){Rec.emit("addExperience",oid,skill,amount);}
 public int getMasteredSkills(){Rec.emit("masteredSkills",oid);return oracle.Oracle.worldInt("mastered",0);}
}
