package fixture.cases.pkgsegment

import a.b.Used
import a.b.Unused
import a.b.Used
import a.b.Aliased as Al
import a.b.AliasUnused as Au
import a.b.InType
import a.b.InTypeArg
import a.b.InAnnotation
import a.b.inCall
import a.b.inCallable
import a.b.inTemplate
import a.b.inNamedArg
import a.b.inSelector
import a.b.InReceiver
import a.b.`backticked`
import a.b.`unusedBackticked`
import a.b.infixFun
import a.b.star.*
import a.b.plus
import a.b.rem
import a.b.assign
import a.b.component1
import a.b.component12
import a.b.componentX
import a.b.getValue
import a.b.provideDelegate
import a.b.pkgsegment
import fixture.cases.pkgsegment.SamePackage
import fixture.cases.pkgsegment.Inner.Nested
import fixture.cases.pkgsegment.SameAliased as Sa
import a.b.InKDoc
import a.b.InKDocQualified
import a.b.KDocFirst
import a.b.ParamName
import a.b.SeeTarget
import a.b.ThrowsTarget
import a.b.FreeKDoc
import a.b.LinkPair
import a.b.LinkPairText
import fixture.cases.pkgsegment.Unused

/**
 * Uses [InKDoc] and [x.y.InKDocQualified] and [KDocFirst.member].
 * @param ParamName nothing
 * @see SeeTarget
 * @throws ThrowsTarget sometimes
 * [LinkPairText][LinkPair]
 */
@InAnnotation
fun cases(x: InType, l: List<InTypeArg>): Al {
    /** [FreeKDoc] */
    inCall()
    val r = ::inCallable
    println("$inTemplate")
    foo(inNamedArg = 1)
    x.inSelector
    InReceiver.foo()
    `backticked`()
    val y = 1 infixFun 2
    return Used()
}
