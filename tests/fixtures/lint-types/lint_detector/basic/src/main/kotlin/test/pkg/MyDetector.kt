package test.pkg

import com.android.tools.lint.detector.api.Detector
import com.intellij.psi.*
import com.intellij.psi.util.PsiTreeUtil
import org.jetbrains.uast.*

open class BaseDetector : Detector()

class MyDetector : BaseDetector() {
    fun badUast(m: PsiMethod, f: PsiField, um: UMethod, ue: UClass, plainPsi: PsiElement, member: PsiMember) {
        m.getBody()
        f.getInitializer()
        um.getParent()
        um.getContainingClass()
        PsiTreeUtil.getParentOfType(um, PsiClass::class.java)
        // Negatives: plain PSI (not UElement) and Kotlin property syntax
        plainPsi.getParent()
        member.getContainingClass()
        PsiTreeUtil.getParentOfType(plainPsi, PsiClass::class.java)
        val p1 = m.body
        val p2 = f.initializer
        val p3 = um.parent
        val p4 = um.containingClass
        // PsiEquals positives & negatives
        val eq1 = plainPsi == m
        val eq2 = plainPsi != m
        val eq3 = plainPsi.equals(m)
        val okNull1 = plainPsi == null
        val okNull2 = null != m
        val okNull3 = plainPsi.equals(null)
        val okRefEq = plainPsi === m
        val okNonPsi = "a" == "b"
    }

    override fun visitAnnotationUsage(context: Any, element: UElement, annotationInfo: Any, usageInfo: Any) {
        super.visitAnnotationUsage(context, element, annotationInfo, usageInfo)
    }

    override fun visitAnnotationUsage(context: Any, element: UElement) {
        super.visitAnnotationUsage(context, element)
    }

    @Suppress("LintImplUseUast", "LintImplPsiEquals")
    fun suppressed(m: PsiMethod, plainPsi: PsiElement) {
        m.getBody()
        val eq = plainPsi == m
    }
}

class NotADetector {
    fun safeOutsideDetector(m: PsiMethod, plainPsi: PsiElement) {
        m.getBody()
        val eq = plainPsi == m
    }
}
