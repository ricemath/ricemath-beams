// Copyright (c) 2026 Kevin J. Rice. Licensed under the MIT licence or the Apache Licence 2.0, at your option.
using System.Text;

namespace RiceMath.Beams;

/// <summary>The error of a call of the library. It holds the error kind and the fields of the error detail.</summary>
public sealed class BeamsException : Exception
{
    private BeamsException(ErrorKind kind, int argumentPosition, uint set, ulong expected, ulong found, ulong index, double expectedValue, double foundValue, string field, string reason)
        : base(Describe(kind, field, reason))
    {
        Kind = kind;
        ArgumentPosition = argumentPosition;
        Set = set;
        Expected = expected;
        Found = found;
        Index = index;
        ExpectedValue = expectedValue;
        FoundValue = foundValue;
        Field = field;
        Reason = reason;
    }

    /// <summary>Gets the kind of the error.</summary>
    public ErrorKind Kind { get; }

    /// <summary>Gets the zero-based position of the argument of the C function, or -1 when no argument applies.</summary>
    public int ArgumentPosition { get; }

    /// <summary>Gets the mask of valid numeric fields: expected 1, found 2, index 4, expected value 8, found value 16.</summary>
    public uint Set { get; }

    /// <summary>Gets the expected count. It is valid when bit 1 of <see cref="Set"/> is set.</summary>
    public ulong Expected { get; }

    /// <summary>Gets the found count. It is valid when bit 2 of <see cref="Set"/> is set.</summary>
    public ulong Found { get; }

    /// <summary>Gets the index of the item. It is valid when bit 4 of <see cref="Set"/> is set.</summary>
    public ulong Index { get; }

    /// <summary>Gets the expected value. It is valid when bit 8 of <see cref="Set"/> is set.</summary>
    public double ExpectedValue { get; }

    /// <summary>Gets the found value. It is valid when bit 16 of <see cref="Set"/> is set.</summary>
    public double FoundValue { get; }

    /// <summary>Gets the name of the input that caused the error.</summary>
    public string Field { get; }

    /// <summary>Gets the reason of the error.</summary>
    public string Reason { get; }

    internal static BeamsException Local(ErrorKind kind, string field, string reason) =>
        new(kind, -1, 0, 0, 0, 0, 0.0, 0.0, field, reason);

    internal static BeamsException From(int status, NDetail detail)
    {
        int code = detail.Code != 0 ? detail.Code : status;
        int kindNumber = code & 255;
        var kind = Enum.IsDefined(typeof(ErrorKind), kindNumber) ? (ErrorKind)kindNumber : ErrorKind.UnknownError;
        int position = (code >> 8) - 1;
        return new BeamsException(
            kind,
            position,
            detail.Set,
            detail.Expected,
            detail.Found,
            detail.Index,
            detail.ExpectedValue,
            detail.FoundValue,
            Text(detail.Field),
            Text(detail.Reason));
    }

    private static string Describe(ErrorKind kind, string field, string reason)
    {
        var text = new StringBuilder(kind.ToString());
        if (field.Length > 0)
        {
            text.Append(": ").Append(field);
        }

        if (reason.Length > 0)
        {
            text.Append(": ").Append(reason);
        }

        return text.ToString();
    }

    private static string Text(ReadOnlySpan<byte> bytes)
    {
        int end = bytes.IndexOf((byte)0);
        return Encoding.UTF8.GetString(end < 0 ? bytes : bytes[..end]);
    }

    private static string Text(Bytes32 bytes) => Text((ReadOnlySpan<byte>)bytes);

    private static string Text(Bytes128 bytes) => Text((ReadOnlySpan<byte>)bytes);
}
