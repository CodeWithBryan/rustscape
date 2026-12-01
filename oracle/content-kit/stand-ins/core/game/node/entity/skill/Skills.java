// Recording stand-in for the Skills a content port reads: the skill constants as the pinned source declares them
// (compile-time constants, inlined by javac as against the original); getStaticLevel, recorded as "staticLevel" and
// answered from the case's "levels" (skill index -> level; absent: a new character's level, 10 for Hitpoints and 1
// for any other skill); getLevel, recorded as "skillLevel" with the player's oid and answered from the case's
// "skills" (absent: a new character's level); getMasteredSkills, recorded as "masteredSkills" and answered from
// "mastered" (0 when absent); addExperience(skill, experience), recorded as "addExperience" with the player's oid;
// level(map, skill), unrecorded, the case's value, failing without it (ContentAPI.getStatLevel's answer, as in the
// quest kit's Skills). Not a port of Skills.
package core.game.node.entity.skill;
import oracle.Rec;
public class Skills {
 /* ORIGINAL_LINE core/game/node/entity/skill/Skills.java :: public static final int ATTACK = 0, */
 final int oid;public Skills(int oid){this.oid=oid;}
 public int getStaticLevel(int skill){Rec.emit("staticLevel",skill);Object v=oracle.Oracle.mapValue("levels",String.valueOf(skill));return v==null?fresh(skill):Rec.n(v);}
 public int getLevel(int skill){Rec.emit("skillLevel",oid,skill);return oracle.Oracle.worldMapInt("skills",String.valueOf(skill),fresh(skill));}
 /** A new character's level: Hitpoints (3) starts at 10, every other skill at 1. */
 static int fresh(int skill){return skill==3?10:1;}
 public static int level(String map,int skill){Object v=oracle.Oracle.mapValue(map,String.valueOf(skill));if(v==null)throw new IllegalStateException("the case has no "+map+"["+skill+"]");return Rec.n(v);}
 public void addExperience(int skill,double experience){Rec.emit("addExperience",oid,skill,experience);}
 public int getMasteredSkills(){Rec.emit("masteredSkills",oid);return oracle.Oracle.worldInt("mastered",0);}
}
