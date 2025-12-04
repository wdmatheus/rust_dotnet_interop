using System.Runtime.InteropServices;

const string input = 
    """
    Hello, World! 
    This is a test string for Base64 encoding and decoding.
    """;

var base64Encoded = Base64Encoder.ToBase64(input);

Console.WriteLine(base64Encoded);
Console.WriteLine(Base64Encoder.FromBase64(base64Encoded));

public static class Base64Encoder
{
    private const string LibraryName = "libbase64_utils"; // sem extensão

    [DllImport(LibraryName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr to_base_64(string input);
    
    [DllImport(LibraryName, CallingConvention = CallingConvention.Cdecl)]
    private static extern IntPtr from_base_64(string input);

    [DllImport(LibraryName, CallingConvention = CallingConvention.Cdecl)]
    private static extern void free_string(IntPtr s);

    public static string ToBase64(string input)
    {
        IntPtr ptr = to_base_64(input);
        if (ptr == IntPtr.Zero)
        {
            return string.Empty;
        }

        try
        {
            return Marshal.PtrToStringUTF8(ptr) ?? string.Empty;
        }
        finally
        {
            free_string(ptr); // Importante: liberar memória alocada pelo Rust
        }
    }
    
    public static string FromBase64(string input)
    {
        IntPtr ptr = from_base_64(input);
        if (ptr == IntPtr.Zero)
        {
            return string.Empty;
        }

        try
        {
            return Marshal.PtrToStringUTF8(ptr) ?? string.Empty;
        }
        finally
        {
            free_string(ptr); // Importante: liberar memória alocada pelo Rust
        }
    }
}
