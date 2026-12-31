// Stand-in for Heroes' Quest's KatrineDialogueFile (not ported): the Shield of Arrav dialogues open it at stage 100 while Heroes'
// Quest runs. No case reaches it; constructing it throws.
package content.region.asgarnia.burthorpe.quest.heroesquest;
public class KatrineDialogueFile extends core.game.dialogue.DialogueFile {
 public KatrineDialogueFile(){throw new IllegalStateException("KatrineDialogueFile is not compiled here");}
 public void handle(int componentID,int buttonID){throw new IllegalStateException("KatrineDialogueFile is not compiled here");}
}
