<?php

declare(strict_types=1);

namespace RiceMath\Beams;

/** The kind of an error. Values 1 to 8 are the kinds of the C library; 255 means no library was found. */
enum ErrorKind: int
{
    case InvalidInput = 1;
    case LengthMismatch = 2;
    case NoValue = 3;
    case NullPointer = 4;
    case Panic = 5;
    case UnknownError = 6;
    case Unavailable = 7;
    case NonFinite = 8;
    case LibraryNotFound = 255;
}
