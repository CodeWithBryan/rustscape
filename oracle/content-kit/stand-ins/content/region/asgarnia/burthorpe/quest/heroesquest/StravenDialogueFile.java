// Stand-in for Heroes' Quest's StravenDialogueFile (not ported): the Shield of Arrav dialogues open it at stage 100 while Heroes'
// Quest runs. No case reaches it; constructing it throws.
package content.region.asgarnia.burthorpe.quest.heroesquest;
public class StravenDialogueFile extends core.game.dialogue.DialogueFile {
 public StravenDialogueFile(){throw new IllegalStateException("StravenDialogueFile is not compiled here");}
 public void handle(int componentID,int buttonID){throw new IllegalStateException("StravenDialogueFile is not compiled here");}
}
