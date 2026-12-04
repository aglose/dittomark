package com.example.impl

import com.example.base.OtherFileBase
import com.example.base.*

class ImportedBase<T : Any> : OtherFileBase<T>()

class StarImportedBase<T : Any> : SamePackageBase<T>()

class LocalNameClash<T : Any> : Scene<T>

interface Scene<T : Any>
