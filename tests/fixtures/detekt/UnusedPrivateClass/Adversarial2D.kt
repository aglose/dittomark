package p4

private class Recv
private class RecvArg
private class Ctx
private class CtxArg
private class Param
private class Ret
private class RetArg
private class GenAnn
private class NullRecvArg

val i: List<RecvArg>.() -> Unit = {}
val j: Recv.() -> Unit = {}
val k: context(Ctx, List<CtxArg>) () -> Unit = {}
val l: (Param) -> List<RetArg> = { emptyList() }
val m: () -> Ret = { TODO() }
@Gen<GenAnn> val n = 1
val o: List<NullRecvArg>?.() -> Unit = {}
