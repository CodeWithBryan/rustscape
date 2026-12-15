// Stand-in for FarmerPayOptionDialogue (content/global/skill/farming/FarmerPayOptionDialogue.kt), the payment
// DialogueFile a gardener opens: its construction is recorded as "FarmerPayOptionDialogue" (the patch's name,
// quickPay) and its handle as "FarmerPayOptionDialogue.handle" (componentID, buttonID), which then ends the file.
// The payment conversation itself is the farming corpus's (fixtures/farming); not modelled here.
package content.global.skill.farming

import core.game.dialogue.DialogueFile

class FarmerPayOptionDialogue(val patch: Patch, val quickPay: Boolean = false) : DialogueFile() {
    init {
        oracle.Rec.emit("FarmerPayOptionDialogue", patch.patch.name, quickPay)
    }

    override fun handle(componentID: Int, buttonID: Int) {
        oracle.Rec.emit("FarmerPayOptionDialogue.handle", componentID, buttonID)
        end()
    }
}
