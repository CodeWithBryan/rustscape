// Stand-in for a slayer task as SlayerMasterDialogue reads it: its tip lines (getTip, unrecorded), from the case's
// "slayer" state (SlayerManager stand-in). Not a port of Tasks.
package content.global.skill.slayer;
public final class Tasks {
 private final String[] tip;Tasks(String[] tip){this.tip=tip;}
 public String[] getTip(){return tip;}
}
