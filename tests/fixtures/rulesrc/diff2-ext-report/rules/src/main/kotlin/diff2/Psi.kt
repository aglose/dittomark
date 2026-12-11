package diff2

import com.intellij.psi.PsiElement
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule

// A project extension named like a member of `Rule`: the member takes one argument (a Finding),
// so a call with an element and a message is this extension's.
internal fun Rule.report(element: PsiElement, message: String) {
    report(Finding(Entity.from(element), message))
}
