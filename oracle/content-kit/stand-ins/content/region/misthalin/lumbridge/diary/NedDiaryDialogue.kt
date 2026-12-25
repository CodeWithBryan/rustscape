// Recording stand-in for NedDiaryDialogue (content/region/misthalin/lumbridge/diary/NedDiaryDialogue.kt), the
// Lumbridge diary's DialogueFile that NedDialogue's last topic loads (the achievement diaries' rewards are not
// ported): its construction is unrecorded, as the original's, and each handle is recorded ("NedDiaryDialogue.handle")
// and does nothing else.
package content.region.misthalin.lumbridge.diary

import core.game.dialogue.DialogueFile

class NedDiaryDialogue : DialogueFile() {
    override fun handle(componentID: Int, buttonID: Int) {
        oracle.Rec.emit("NedDiaryDialogue.handle", componentID, buttonID)
    }
}
