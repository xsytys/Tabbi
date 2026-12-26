using System.Runtime.InteropServices;

namespace Tabbi;

// The shell owns the window while the WebView executable is being replaced.
internal sealed class UpdateProgress : IDisposable
{
    [ComImport, Guid("EBBC7C04-315E-11D2-B62F-006097DF5BD4"), InterfaceType(ComInterfaceType.InterfaceIsIUnknown)]
    interface IProgressDialog
    {
        void StartProgressDialog(nint parent, nint outer, uint flags, nint reserved);
        void StopProgressDialog();
        void SetTitle([MarshalAs(UnmanagedType.LPWStr)] string title);
        void SetAnimation(nint module, ushort resource);
        [PreserveSig] int HasUserCancelled();
        void SetProgress(uint done, uint total);
        void SetProgress64(ulong done, ulong total);
        void SetLine(uint line, [MarshalAs(UnmanagedType.LPWStr)] string text, int compact, nint reserved);
    }
    IProgressDialog? window;
    readonly bool ru = System.Globalization.CultureInfo.CurrentUICulture.TwoLetterISOLanguageName == "ru";
    void Show(Action<IProgressDialog> action)
    {
        if (window == null) return;
        try { action(window); }
        catch (COMException) { } // A missing desktop must never prevent recovery.
    }
    public UpdateProgress()
    {
        try
        {
            var cls = Type.GetTypeFromCLSID(new Guid("F8383852-FCD3-11d1-A6B9-006097DF5BD4"))!;
            window = (IProgressDialog?)Activator.CreateInstance(cls);
            Show(w =>
            {
                w.SetTitle("Tabbi");
                w.StartProgressDialog(0, 0, 0x84, 0); // PROGDLG_NOCANCEL | PROGDLG_NOTIME
                w.SetLine(1, ru ? "Установка обновления" : "Installing update", 0, 0);
            });
        }
        catch (Exception e) when (e is COMException or InvalidCastException or System.Reflection.TargetInvocationException) { }
    }
    public void Files(int done, int count) => Show(w => w.SetProgress((uint)done, (uint)count + 1));
    public void Starting() => Show(w =>
    {
        w.SetLine(1, ru ? "Запуск Tabbi и проверка связи с драйвером" : "Starting Tabbi and checking the driver connection", 0, 0);
        w.SetProgress(1, 1);
    });
    public void Restoring() => Show(w => w.SetLine(1, ru ? "Восстановление предыдущей версии" : "Restoring previous version", 0, 0));
    public void Dispose() => Show(w => w.StopProgressDialog());
}
