Add-Type @"
using System; using System.Runtime.InteropServices;
public static class V {
 [DllImport("user32.dll")] public static extern IntPtr GetWindowLongPtrW(IntPtr h,int i);
 [DllImport("user32.dll")] public static extern IntPtr SetWindowLongPtrW(IntPtr h,int i,IntPtr v);
 [DllImport("user32.dll")] public static extern bool SetWindowPos(IntPtr h,IntPtr a,int x,int y,int w,int e,uint f);
}
"@
$h=[IntPtr]((Wins (App).Id | ? { $_.Current.Name -eq "Mini deck" }).Current.NativeWindowHandle); "{0:X}" -f [int64][V]::GetWindowLongPtrW($h,-16); "{0:X}" -f [int64][V]::GetWindowLongPtrW($h,-20)
Click 1730 897; Zz 1; "{0:X}" -f [int64][V]::GetWindowLongPtrW($h,-16); Shot click 1500 780 420 250
[U]::SetForegroundWindow($h); Zz 1; Shot fg 1500 780 420 250; "{0:X}" -f [int64][V]::GetWindowLongPtrW($h,-16)
