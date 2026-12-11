package probe

import dev.detekt.api.*
import dev.detekt.api.Entity
import dev.detekt.api.Finding
import dev.detekt.api.Rule
import dev.detekt.api.RuleSet
import dev.detekt.api.RuleSetId
import dev.detekt.api.RuleSetProvider
import dev.detekt.api.config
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
    override val ruleSetId = RuleSetId("ProbeRuleSet")

    override fun instance(): RuleSet = RuleSet(
        ruleSetId,
        listOf(
            ::ProbeVisitOrder,
            ::ProbePrune,
            ::ProbeEntities,
            ::ProbeStateful,
            ::ProbeOptions,
            ::ProbeDefaultInactive,
            ::ProbeBundledOption,
            ::ProbeNoBundledEntry,
        ),
    )
}

/**
 * Measures preVisit / visit / postVisit / visitKtFile / KtVisitor delegation order
 * and KDoc descent in detekt 2.x.
 */
class ProbeVisitOrder(config: Config) : Rule(config, "Probe visit order and KDoc descent") {
    private val events = mutableListOf<String>()
    private val kdocEvents = mutableListOf<String>()
    private var currentFileName: String = ""

    override fun preVisit(root: KtFile) {
        currentFileName = root.name
        if (currentFileName == "FileB.kt") events.add("preVisit")
        super.preVisit(root)
    }

    override fun visit(root: KtFile) {
        currentFileName = root.name
        if (currentFileName == "FileB.kt") events.add("visit:before")
        super.visit(root)
        if (currentFileName == "FileB.kt") {
            events.add("visit:after")
            report(Finding(Entity.from(root), "afterVisit=${events.last()}"))
        }
    }

    override fun postVisit(root: KtFile) {
        super.postVisit(root)
        if (root.name == "FileB.kt") {
            events.add("postVisit")
            report(Finding(Entity.from(root), "trace=${events.joinToString(";")}"))
        } else if (root.name == "FileA.kt") {
            report(Finding(Entity.from(root), "kdoc=${kdocEvents.joinToString(";")}"))
        }
    }

    override fun visitKtFile(file: KtFile) {
        if (currentFileName == "FileB.kt") events.add("visitKtFile:before")
        super.visitKtFile(file)
        if (currentFileName == "FileB.kt") events.add("visitKtFile:after")
    }

    override fun visitClass(klass: KtClass) {
        if (currentFileName == "FileB.kt") events.add("visitClass:before(${klass.name})")
        super.visitClass(klass)
        if (currentFileName == "FileB.kt") events.add("visitClass:after(${klass.name})")
    }

    override fun visitClassOrObject(classOrObject: KtClassOrObject) {
        if (currentFileName == "FileB.kt") events.add("visitClassOrObject:before(${classOrObject.name})")
        super.visitClassOrObject(classOrObject)
        if (currentFileName == "FileB.kt") events.add("visitClassOrObject:after(${classOrObject.name})")
    }

    override fun visitNamedDeclaration(declaration: KtNamedDeclaration) {
        if (currentFileName == "FileB.kt") events.add("visitNamedDeclaration:before(${declaration.name})")
        super.visitNamedDeclaration(declaration)
        if (currentFileName == "FileB.kt") events.add("visitNamedDeclaration:after(${declaration.name})")
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        if (currentFileName == "FileB.kt") events.add("visitNamedFunction:before(${function.name})")
        super.visitNamedFunction(function)
        if (currentFileName == "FileB.kt") events.add("visitNamedFunction:after(${function.name})")
    }

    override fun visitProperty(property: KtProperty) {
        if (currentFileName == "FileB.kt") events.add("visitProperty(${property.name})")
        super.visitProperty(property)
    }

    override fun visitCallExpression(expression: KtCallExpression) {
        if (currentFileName == "FileB.kt") events.add("visitCall(${expression.text})")
        super.visitCallExpression(expression)
    }

    override fun visitLambdaExpression(lambdaExpression: KtLambdaExpression) {
        if (currentFileName == "FileB.kt") events.add("visitLambda")
        super.visitLambdaExpression(lambdaExpression)
    }

    override fun visitKtElement(element: KtElement) {
        if (currentFileName == "FileA.kt") {
            val simple = element.javaClass.simpleName
            if (simple.startsWith("KDoc")) {
                kdocEvents.add("$simple(${element.text.replace("\n", "\\n").take(24)})")
            }
        }
        super.visitKtElement(element)
    }
}

/**
 * Measures traversal pruning when `super.visitClass` is omitted, plus before/after super ordering.
 */
class ProbePrune(config: Config) : Rule(config, "Probe super call pruning") {
    override fun visitClass(klass: KtClass) {
        if (klass.name == "Pruned") {
            // Deliberately do NOT call super.visitClass(klass)
            return
        }
        if (klass.name == "Kept") {
            report(Finding(Entity.atName(klass), "before-super:Kept"))
            super.visitClass(klass)
            report(Finding(Entity.atName(klass), "after-super:Kept"))
            return
        }
        super.visitClass(klass)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        if (function.name == "shouldNotVisit" || function.name == "shouldVisit") {
            report(Finding(Entity.atName(function), "visited:${function.name}"))
        }
        super.visitNamedFunction(function)
    }
}

/**
 * Measures Entity.from, Entity.atName, Entity.from(nameIdentifier), bound KDoc/comment starts,
 * baseline signatures, and duplicate reports at the same location.
 */
class ProbeEntities(config: Config) : Rule(config, "Probe Entity locations and baseline signatures") {
    override fun visitClass(klass: KtClass) {
        if (klass.name == "Outer") {
            report(Finding(Entity.from(klass), "from:class:Outer"))
            report(Finding(Entity.atName(klass), "atName:class:Outer"))
            klass.nameIdentifier?.let { report(Finding(Entity.from(it), "fromNameId:class:Outer")) }
        }
        super.visitClass(klass)
    }

    override fun visitObjectDeclaration(declaration: KtObjectDeclaration) {
        if (declaration.isCompanion()) {
            val tag = declaration.name ?: "<unnamed>"
            report(Finding(Entity.from(declaration), "from:companion:$tag"))
            report(Finding(Entity.atName(declaration), "atName:companion:$tag"))
            declaration.nameIdentifier?.let { report(Finding(Entity.from(it), "fromNameId:companion:$tag")) }
        }
        super.visitObjectDeclaration(declaration)
    }

    override fun visitProperty(property: KtProperty) {
        if (property.name == "prop") {
            report(Finding(Entity.from(property), "from:prop:prop"))
            report(Finding(Entity.atName(property), "atName:prop:prop"))
            property.nameIdentifier?.let { report(Finding(Entity.from(it), "fromNameId:prop:prop")) }
        }
        super.visitProperty(property)
    }

    override fun visitNamedFunction(function: KtNamedFunction) {
        if (function.name == "method") {
            report(Finding(Entity.from(function), "from:fun:method"))
            report(Finding(Entity.atName(function), "atName:fun:method"))
            report(Finding(Entity.atName(function), "atName:fun:method:duplicate"))
            function.nameIdentifier?.let { report(Finding(Entity.from(it), "fromNameId:fun:method")) }
        }
        super.visitNamedFunction(function)
    }

    override fun visitCallExpression(expression: KtCallExpression) {
        if (expression.calleeExpression?.text == "helperCall") {
            report(Finding(Entity.from(expression), "from:call:helperCall"))
        }
        super.visitCallExpression(expression)
    }
}

/**
 * Measures whether detekt instantiates one rule instance per file or reuses one across files,
 * plus exact KtFile.name and KtFile.virtualFilePath shape.
 */
class ProbeStateful(config: Config) : Rule(config, "Probe per-file instance and KtFile.name") {
    private var visitCount = 0
    private val seen = mutableListOf<String>()

    override fun visitKtFile(file: KtFile) {
        visitCount += 1
        seen.add(file.name)
        val vfPath = file.virtualFilePath
        val vfShape = when {
            vfPath == file.name -> "same-as-name"
            vfPath.startsWith("/") -> "abs:${vfPath.substringAfterLast('/')}"
            else -> "rel:$vfPath"
        }
        report(
            Finding(
                Entity.from(file),
                "count=$visitCount seen=${seen.joinToString(",")} name=${file.name} vfPath=$vfShape",
            ),
        )
        super.visitKtFile(file)
    }
}

/**
 * Measures `by config(...)`, `config.valueOrDefault(...)`, and severity configuration.
 */
class ProbeOptions(config: Config) : Rule(config, "Probe option reading and severity") {
    private val strOpt: String by config("code-default-str")
    private val intOpt: Int by config(42)
    private val boolOpt: Boolean by config(false)
    private val listOpt: List<String> by config(listOf("a", "b"))
    private val rawOpt: String = config.valueOrDefault("rawKey", "code-default-raw")

    override fun visitKtFile(file: KtFile) {
        if (file.name == "FileB.kt") {
            report(
                Finding(
                    Entity.from(file),
                    "str=$strOpt int=$intOpt bool=$boolOpt list=${listOpt.joinToString("|")} raw=$rawOpt",
                ),
            )
        }
        super.visitKtFile(file)
    }
}

/**
 * Active in bundled `config/config.yml`, omitted from project `detekt.yml`.
 */
class ProbeDefaultInactive(config: Config) : Rule(config, "Probe bundled active: true without project entry") {
    override fun visitKtFile(file: KtFile) {
        if (file.name == "FileB.kt") {
            report(Finding(Entity.from(file), "default-inactive-fired"))
        }
        super.visitKtFile(file)
    }
}

/**
 * Has `bundledOpt: from-bundled-config` in bundled `config/config.yml`, activated in project
 * `detekt.yml` without overriding `bundledOpt`.
 */
class ProbeBundledOption(config: Config) : Rule(config, "Probe bundled option default inheritance") {
    private val bundledOpt: String by config("from-code-default")

    override fun visitKtFile(file: KtFile) {
        if (file.name == "FileB.kt") {
            report(Finding(Entity.from(file), "bundledOpt=$bundledOpt"))
        }
        super.visitKtFile(file)
    }
}

/**
 * Omitted from both bundled `config/config.yml` and project `detekt.yml`.
 */
class ProbeNoBundledEntry(config: Config) : Rule(config, "Probe rule absent from both configs") {
    override fun visitKtFile(file: KtFile) {
        if (file.name == "FileB.kt") {
            report(Finding(Entity.from(file), "no-bundled-entry-fired"))
        }
        super.visitKtFile(file)
    }
}
