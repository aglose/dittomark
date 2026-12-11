package probe

import io.gitlab.arturbosch.detekt.api.CodeSmell
import io.gitlab.arturbosch.detekt.api.Config
import io.gitlab.arturbosch.detekt.api.Debt
import io.gitlab.arturbosch.detekt.api.Entity
import io.gitlab.arturbosch.detekt.api.Issue
import io.gitlab.arturbosch.detekt.api.Rule
import io.gitlab.arturbosch.detekt.api.RuleSet
import io.gitlab.arturbosch.detekt.api.RuleSetProvider
import io.gitlab.arturbosch.detekt.api.Severity
import io.gitlab.arturbosch.detekt.api.config
import org.jetbrains.kotlin.psi.KtCallExpression
import org.jetbrains.kotlin.psi.KtClass
import org.jetbrains.kotlin.psi.KtClassOrObject
import org.jetbrains.kotlin.psi.KtElement
import org.jetbrains.kotlin.psi.KtFile
import org.jetbrains.kotlin.psi.KtLambdaExpression
import org.jetbrains.kotlin.psi.KtNamedDeclaration
import org.jetbrains.kotlin.psi.KtNamedFunction
import org.jetbrains.kotlin.psi.KtObjectDeclaration
import org.jetbrains.kotlin.psi.KtProperty

class ProbeRuleSetProvider : RuleSetProvider {
    override val ruleSetId: String = "ProbeRuleSet"

    override fun instance(config: Config): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ProbeVisitOrder(config),
            ProbePrune(config),
            ProbeEntities(config),
            ProbeStateful(config),
            ProbeOptions(config),
            ProbeDefaultInactive(config),
            ProbeBundledOption(config),
            ProbeNoBundledEntry(config),
            ProbeEmptyMessage(config),
        ),
    )
}

class ProbeVisitOrder(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe visit order and KDoc descent",
        debt = Debt.FIVE_MINS,
    )

    private val events = mutableListOf<String>()
    private val kdocEvents = mutableListOf<String>()
    private var currentBaseName: String = ""

    private fun baseName(file: KtFile): String = file.name.substringAfterLast('/')

    override fun preVisit(root: KtFile) {
        currentBaseName = baseName(root)
        if (currentBaseName == "FileB.kt") events.add("preVisit")
        super.preVisit(root)
    }

    override fun visit(root: KtFile) {
        currentBaseName = baseName(root)
        if (currentBaseName == "FileB.kt") events.add("visit:before")
        super.visit(root)
        if (currentBaseName == "FileB.kt") {
            events.add("visit:after")
            report(CodeSmell(issue, Entity.from(root), "afterVisit=${events.last()}"))
        }
    }

    override fun postVisit(root: KtFile) {
        super.postVisit(root)
        val bn = baseName(root)
        if (bn == "FileB.kt") {
            events.add("postVisit")
            report(CodeSmell(issue, Entity.from(root), "trace=${events.joinToString(";")}"))
        } else if (bn == "FileA.kt") {
            report(CodeSmell(issue, Entity.from(root), "kdoc=${kdocEvents.joinToString(";")}"))
        }
    }

    override fun visitKtFile(file: KtFile) {
        if (currentBaseName == "FileB.kt") events.add("visitKtFile:before")
        super.visitKtFile(file)
        if (currentBaseName == "FileB.kt") events.add("visitKtFile:after")
    }

    override fun visitClass(klass: KtClass) {
        if (currentBaseName == "FileB.kt") events.add("visitClass:before(${klass.name})")
        super.visitClass(klass)
        if (currentBaseName == "FileB.kt") events.add("visitClass:after(${klass.name})")
    }

    override fun visitClassOrObject(classOrObject: KtClassOrObject) {
        if (currentBaseName == "FileB.kt") events.add("visitClassOrObject:before(${classOrObject.name})")
        super.visitClassOrObject(classOrObject)
        if (currentBaseName == "FileB.kt") events.add("visitClassOrObject:after(${classOrObject.name})")
    }

    override fun visitNamedDeclaration(declaration: KtNamedDeclaration) {
        if (currentBaseName == "FileB.kt") events.add("visitNamedDeclaration:before(${declaration.name})")
        super.visitNamedDeclaration(declaration)
        if (currentBaseName == "FileB.kt") events.add("visitNamedDeclaration:after(${declaration.name})")
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        if (currentBaseName == "FileB.kt") events.add("visitNamedFunction:before(${function.name})")
        super.visitNamedFunction(function)
        if (currentBaseName == "FileB.kt") events.add("visitNamedFunction:after(${function.name})")
    }

    override fun visitProperty(property: KtProperty) {
        if (currentBaseName == "FileB.kt") events.add("visitProperty(${property.name})")
        super.visitProperty(property)
    }

    override fun visitCallExpression(expression: KtCallExpression) {
        if (currentBaseName == "FileB.kt") events.add("visitCall(${expression.text})")
        super.visitCallExpression(expression)
    }

    override fun visitLambdaExpression(lambdaExpression: KtLambdaExpression) {
        if (currentBaseName == "FileB.kt") events.add("visitLambda")
        super.visitLambdaExpression(lambdaExpression)
    }

    override fun visitKtElement(element: KtElement) {
        if (currentBaseName == "FileA.kt") {
            val simple = element.javaClass.simpleName
            if (simple.startsWith("KDoc")) {
                kdocEvents.add("$simple(${element.text.replace("\n", "\\n").take(24)})")
            }
        }
        super.visitKtElement(element)
    }
}

class ProbePrune(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe super call pruning",
        debt = Debt.FIVE_MINS,
    )

    override fun visitClass(klass: KtClass) {
        if (klass.name == "Pruned") {
            return
        }
        if (klass.name == "Kept") {
            report(CodeSmell(issue, Entity.atName(klass), "before-super:Kept"))
            super.visitClass(klass)
            report(CodeSmell(issue, Entity.atName(klass), "after-super:Kept"))
            return
        }
        super.visitClass(klass)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        if (function.name == "shouldNotVisit" || function.name == "shouldVisit") {
            report(CodeSmell(issue, Entity.atName(function), "visited:${function.name}"))
        }
        super.visitNamedFunction(function)
    }
}

class ProbeEntities(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe Entity locations and baseline signatures",
        debt = Debt.FIVE_MINS,
    )

    override fun visitClass(klass: KtClass) {
        if (klass.name == "Outer") {
            report(CodeSmell(issue, Entity.from(klass), "from:class:Outer"))
            report(CodeSmell(issue, Entity.atName(klass), "atName:class:Outer"))
            klass.nameIdentifier?.let { report(CodeSmell(issue, Entity.from(it), "fromNameId:class:Outer")) }
        }
        super.visitClass(klass)
    }

    override fun visitObjectDeclaration(declaration: KtObjectDeclaration) {
        if (declaration.isCompanion()) {
            val tag = declaration.name ?: "<unnamed>"
            report(CodeSmell(issue, Entity.from(declaration), "from:companion:$tag"))
            report(CodeSmell(issue, Entity.atName(declaration), "atName:companion:$tag"))
            declaration.nameIdentifier?.let { report(CodeSmell(issue, Entity.from(it), "fromNameId:companion:$tag")) }
        }
        super.visitObjectDeclaration(declaration)
    }

    override fun visitProperty(property: KtProperty) {
        if (property.name == "prop") {
            report(CodeSmell(issue, Entity.from(property), "from:prop:prop"))
            report(CodeSmell(issue, Entity.atName(property), "atName:prop:prop"))
            property.nameIdentifier?.let { report(CodeSmell(issue, Entity.from(it), "fromNameId:prop:prop")) }
        }
        super.visitProperty(property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        if (function.name == "method") {
            report(CodeSmell(issue, Entity.from(function), "from:fun:method"))
            report(CodeSmell(issue, Entity.atName(function), "atName:fun:method"))
            report(CodeSmell(issue, Entity.atName(function), "atName:fun:method:duplicate"))
            function.nameIdentifier?.let { report(CodeSmell(issue, Entity.from(it), "fromNameId:fun:method")) }
        }
        super.visitNamedFunction(function)
    }

    override fun visitCallExpression(expression: KtCallExpression) {
        if (expression.calleeExpression?.text == "helperCall") {
            report(CodeSmell(issue, Entity.from(expression), "from:call:helperCall"))
        }
        super.visitCallExpression(expression)
    }
}

class ProbeStateful(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe per-file instance and KtFile.name",
        debt = Debt.FIVE_MINS,
    )

    private var visitCount = 0
    private val seen = mutableListOf<String>()

    override fun visitKtFile(file: KtFile) {
        visitCount += 1
        val base = file.name.substringAfterLast('/')
        seen.add(base)
        val nameShape = when {
            !file.name.contains('/') -> "basename:${file.name}"
            file.name.startsWith("/") -> "abs:$base"
            else -> "rel:${file.name}"
        }
        val vfPath = file.virtualFilePath
        val vfShape = when {
            vfPath == file.name -> "same-as-name"
            vfPath.startsWith("/") -> "abs:${vfPath.substringAfterLast('/')}"
            else -> "rel:$vfPath"
        }
        report(
            CodeSmell(
                issue,
                Entity.from(file),
                "count=$visitCount seen=${seen.joinToString(",")} name=$nameShape vfPath=$vfShape",
            ),
        )
        super.visitKtFile(file)
    }
}

class ProbeOptions(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe option reading and severity",
        debt = Debt.FIVE_MINS,
    )

    private val strOpt: String by config("code-default-str")
    private val intOpt: Int by config(42)
    private val boolOpt: Boolean by config(false)
    private val listOpt: List<String> by config(listOf("a", "b"))
    private val rawOpt: String = valueOrDefault("rawKey", "code-default-raw")

    override fun visitKtFile(file: KtFile) {
        if (file.name.substringAfterLast('/') == "FileB.kt") {
            report(
                CodeSmell(
                    issue,
                    Entity.from(file),
                    "str=$strOpt int=$intOpt bool=$boolOpt list=${listOpt.joinToString("|")} raw=$rawOpt",
                ),
            )
        }
        super.visitKtFile(file)
    }
}

class ProbeDefaultInactive(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe bundled active: true without project entry",
        debt = Debt.FIVE_MINS,
    )

    override fun visitKtFile(file: KtFile) {
        if (file.name.substringAfterLast('/') == "FileB.kt") {
            report(CodeSmell(issue, Entity.from(file), "default-inactive-fired"))
        }
        super.visitKtFile(file)
    }
}

class ProbeBundledOption(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe bundled option default inheritance",
        debt = Debt.FIVE_MINS,
    )

    private val bundledOpt: String by config("from-code-default")

    override fun visitKtFile(file: KtFile) {
        if (file.name.substringAfterLast('/') == "FileB.kt") {
            report(CodeSmell(issue, Entity.from(file), "bundledOpt=$bundledOpt"))
        }
        super.visitKtFile(file)
    }
}

class ProbeNoBundledEntry(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Probe rule absent from both configs",
        debt = Debt.FIVE_MINS,
    )

    override fun visitKtFile(file: KtFile) {
        if (file.name.substringAfterLast('/') == "FileB.kt") {
            report(CodeSmell(issue, Entity.from(file), "no-bundled-entry-fired"))
        }
        super.visitKtFile(file)
    }
}

/**
 * 1.x specific: measures what detekt 1.23.8 emits in Checkstyle XML when CodeSmell.message is empty.
 */
class ProbeEmptyMessage(config: Config) : Rule(config) {
    override val issue = Issue(
        id = javaClass.simpleName,
        severity = Severity.CodeSmell,
        description = "Issue description fallback text",
        debt = Debt.FIVE_MINS,
    )

    override fun visitKtFile(file: KtFile) {
        if (file.name.substringAfterLast('/') == "FileB.kt") {
            report(CodeSmell(issue, Entity.from(file), ""))
        }
        super.visitKtFile(file)
    }
}
