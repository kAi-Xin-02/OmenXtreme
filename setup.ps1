param([ValidateSet("Prepare","Finish","Remove")]$Stage)
$ErrorActionPreference="Stop"
$identity = [Security.Principal.WindowsIdentity]::GetCurrent()
$AccountSid=$identity.User.Value
$destination=$PSScriptRoot
$exe=Join-Path $destination "OmenXtreme.exe"
$taskName="Victus Control $AccountSid"
$listenerName="Omen Xtreme Keyboard $AccountSid"
$shortcut=Join-Path ([Environment]::GetFolderPath("Desktop")) "Omen Xtreme.lnk"
if ($Stage -ne "Finish"){
    foreach($name in $taskName,$listenerName){
        $task=Get-ScheduledTask -TaskName $name -ErrorAction SilentlyContinue
        if($task){
            if($task.Actions.Execute -ne $exe){throw "Unexpected task target"}
            Stop-ScheduledTask -InputObject $task
            if($Stage -eq "Remove"){ Unregister-ScheduledTask -InputObject $task -Confirm:$false }
        }
    }
    foreach($proc in Get-Process -Name OmenXtreme -ErrorAction SilentlyContinue){
        if($proc.Path -eq $exe){
            Stop-Process -InputObject $proc -Force -ErrorAction SilentlyContinue
            if(!$proc.WaitForExit(5000)){throw "Close Omen Xtreme"}
        }
    }
    if($Stage -eq "Remove"){
        Remove-Item -LiteralPath $shortcut,(Join-Path ([Environment]::GetFolderPath("Programs")) "Omen Xtreme.lnk") -ErrorAction SilentlyContinue
    }
    exit 0
}
$settings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances Parallel -ExecutionTimeLimit ([TimeSpan]::Zero)
    $principal = New-ScheduledTaskPrincipal -UserId $AccountSid -LogonType Interactive -RunLevel Highest
    $launchAction = New-ScheduledTaskAction -Execute $exe -WorkingDirectory $destination
    Register-ScheduledTask -TaskName $taskName -Action $launchAction -Principal $principal -Settings $settings -Force | Out-Null
    $listenerAction = New-ScheduledTaskAction -Execute $exe -Argument '--omen-listener' -WorkingDirectory $destination
    $listenerTrigger = New-ScheduledTaskTrigger -AtLogOn -User $identity.Name
    $listenerSettings = New-ScheduledTaskSettingsSet -AllowStartIfOnBatteries -DontStopIfGoingOnBatteries -MultipleInstances IgnoreNew -ExecutionTimeLimit ([TimeSpan]::Zero) -RestartCount 3 -RestartInterval (New-TimeSpan -Minutes 1)
    Register-ScheduledTask -TaskName $listenerName -Action $listenerAction -Trigger $listenerTrigger -Principal $principal -Settings $listenerSettings -Force | Out-Null
    Start-ScheduledTask -TaskName $listenerName
    $link = (New-Object -ComObject WScript.Shell).CreateShortcut($shortcut)
    $link.TargetPath = Join-Path $env:SystemRoot 'System32\schtasks.exe'
    $link.Arguments = '/Run /TN "' + $taskName + '"'
    $icon = Join-Path $destination 'Falcon.ico'

    $link.IconLocation = "$icon,0"
    $link.WindowStyle = 7
    $link.WorkingDirectory = $destination
    $link.Save()
    $programs = [Environment]::GetFolderPath('Programs')
    Copy-Item -LiteralPath $shortcut -Destination (Join-Path $programs 'Omen Xtreme.lnk') -Force
    Start-ScheduledTask -TaskName $taskName
