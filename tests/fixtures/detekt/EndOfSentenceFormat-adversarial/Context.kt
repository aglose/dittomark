package adv

/** Context parameters bind a doc comment, as function parameters do. */
context(/** @deprecated ctx */ c: Int) fun withContext() = c

/** Two of them. */
context(
    /** No end of sentence */
    first: String,
    // A plain comment is not bound.
    /** @deprecated second */ second: Int,
) fun twoContexts() = first.length + second

/** A context on a property. */
context(/** @deprecated onProperty */ p: Int)
val withContextProperty: Int get() = p
