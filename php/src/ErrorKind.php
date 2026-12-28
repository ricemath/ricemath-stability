<?php

declare(strict_types=1);

namespace RiceMath\Stability;

/** The kind of an error of the C library; LibraryNotFound is raised by the PHP loader. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case NotFinite = 2;
    case NotConverged = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case Jump = 7;
    case LibraryNotFound = 100;

    /** Return the kind for a C kind number; an unknown number gives UnknownError. */
    public static function fromCode(int $kind): self
    {
        return self::tryFrom($kind) ?? self::UnknownError;
    }
}
