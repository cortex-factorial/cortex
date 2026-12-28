$ErrorActionPreference = 'Stop'
Add-Type -AssemblyName PresentationFramework, PresentationCore, WindowsBase, System.Windows.Forms

$source = $PSScriptRoot
$script:cortex = if ($env:CORTEX_HOME) { $env:CORTEX_HOME } else { Join-Path $env:USERPROFILE 'cortex' }
$script:team = 'software-house'
$script:build = $null
$log = Join-Path $env:TEMP 'cortex-install.log'

$window = [Windows.Markup.XamlReader]::Parse(@'
<Window xmlns="http://schemas.microsoft.com/winfx/2006/xaml/presentation" xmlns:x="http://schemas.microsoft.com/winfx/2006/xaml"
  Title="Cortex Harness" Width="940" SizeToContent="Height" ResizeMode="CanMinimize" WindowStartupLocation="CenterScreen"
  Background="#181D2B" Foreground="#F3F4F6" FontFamily="Segoe UI" FontSize="15" UseLayoutRounding="True">
  <Window.Resources>
    <Style x:Key="Card" TargetType="RadioButton">
      <Setter Property="Margin" Value="0,0,14,0"/>
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Foreground" Value="#F3F4F6"/>
      <Setter Property="Template"><Setter.Value>
        <ControlTemplate TargetType="RadioButton">
          <Border x:Name="Edge" Background="#202638" BorderBrush="#3A4258" BorderThickness="3" CornerRadius="10">
            <ContentPresenter Margin="8"/>
          </Border>
          <ControlTemplate.Triggers>
            <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="Edge" Property="BorderBrush" Value="#60A5FA"/></Trigger>
            <Trigger Property="IsChecked" Value="True"><Setter TargetName="Edge" Property="BorderBrush" Value="#FFB020"/><Setter TargetName="Edge" Property="Background" Value="#2A3047"/></Trigger>
          </ControlTemplate.Triggers>
        </ControlTemplate>
      </Setter.Value></Setter>
    </Style>
    <Style TargetType="Button">
      <Setter Property="Cursor" Value="Hand"/>
      <Setter Property="Foreground" Value="#F3F4F6"/>
      <Setter Property="Background" Value="#2D354B"/>
      <Setter Property="Padding" Value="22,10"/>
      <Setter Property="Margin" Value="10,0,0,0"/>
      <Setter Property="Template"><Setter.Value>
        <ControlTemplate TargetType="Button">
          <Border x:Name="Face" Background="{TemplateBinding Background}" CornerRadius="8" Padding="{TemplateBinding Padding}">
            <ContentPresenter HorizontalAlignment="Center" VerticalAlignment="Center"/>
          </Border>
          <ControlTemplate.Triggers>
            <Trigger Property="IsMouseOver" Value="True"><Setter TargetName="Face" Property="Opacity" Value="0.85"/></Trigger>
          </ControlTemplate.Triggers>
        </ControlTemplate>
      </Setter.Value></Setter>
    </Style>
    <Style x:Key="Main" TargetType="Button" BasedOn="{StaticResource {x:Type Button}}">
      <Setter Property="Background" Value="#186FFE"/>
      <Setter Property="FontWeight" Value="SemiBold"/>
    </Style>
    <Style x:Key="Quiet" TargetType="TextBlock">
      <Setter Property="Foreground" Value="#B8C0D0"/>
      <Setter Property="TextWrapping" Value="Wrap"/>
    </Style>
  </Window.Resources>
  <ScrollViewer VerticalScrollBarVisibility="Auto">
  <StackPanel>
    <Image x:Name="Hero" Stretch="Uniform" AutomationProperties.Name="Cortex Harness"/>
    <Grid Margin="28,18,28,22">
      <StackPanel x:Name="Pick">
        <TextBlock Text="Hello! Which team would you like?" FontSize="24" FontWeight="SemiBold"/>
        <TextBlock Style="{StaticResource Quiet}" Margin="0,4,0,16" Text="You can add another one later. Just start this again."/>
        <UniformGrid Columns="4" Margin="0,0,-14,0">
          <RadioButton x:Name="Software" Style="{StaticResource Card}" IsChecked="True" AutomationProperties.Name="Software house">
            <StackPanel><Image x:Name="SoftwareArt"/><TextBlock Text="Software house" FontSize="17" FontWeight="SemiBold" Margin="4,10,4,2"/><TextBlock Style="{StaticResource Quiet}" Margin="4,0,4,6" FontSize="14" Text="Build, fix, test and release software"/></StackPanel>
          </RadioButton>
          <RadioButton x:Name="Accounting" Style="{StaticResource Card}" AutomationProperties.Name="Accounting office">
            <StackPanel><Image x:Name="AccountingArt"/><TextBlock Text="Accounting office" FontSize="17" FontWeight="SemiBold" Margin="4,10,4,2"/><TextBlock Style="{StaticResource Quiet}" Margin="4,0,4,6" FontSize="14" Text="Keep the books of your clients"/></StackPanel>
          </RadioButton>
          <RadioButton x:Name="Web" Style="{StaticResource Card}" AutomationProperties.Name="Web studio">
            <StackPanel><Image x:Name="WebArt"/><TextBlock Text="Web studio" FontSize="17" FontWeight="SemiBold" Margin="4,10,4,2"/><TextBlock Style="{StaticResource Quiet}" Margin="4,0,4,6" FontSize="14" Text="Web sites and sales material"/></StackPanel>
          </RadioButton>
          <RadioButton x:Name="Own" Style="{StaticResource Card}" AutomationProperties.Name="Pick your own">
            <StackPanel><Image x:Name="OwnArt"/><TextBlock Text="Pick your own" FontSize="17" FontWeight="SemiBold" Margin="4,10,4,2"/><TextBlock Style="{StaticResource Quiet}" Margin="4,0,4,6" FontSize="14" Text="FDE mode: build a harness for a client, with Myelin as your guide"/></StackPanel>
          </RadioButton>
        </UniformGrid>
        <DockPanel Margin="0,20,0,0">
          <Button x:Name="Change" DockPanel.Dock="Right" Content="Change" Padding="14,6"/>
          <TextBlock VerticalAlignment="Center" TextTrimming="CharacterEllipsis"><Run Foreground="#B8C0D0" Text="Its home: "/><Run x:Name="Place"/></TextBlock>
        </DockPanel>
        <CheckBox x:Name="OnPath" IsChecked="True" Margin="0,14,0,0" Foreground="#F3F4F6">
          <TextBlock TextWrapping="Wrap" Text="Let the chats find Cortex by name (adds its folder to your own Path)"/>
        </CheckBox>
        <Border x:Name="Again" Visibility="Collapsed" Background="#2A3047" CornerRadius="8" Padding="14,10" Margin="0,16,0,0">
          <TextBlock TextWrapping="Wrap" Text="Cortex already lives here, so this will update it. Your ledger and its history stay. If you edited the praxis or skill files that came with it, those edits are replaced. Close its chats first."/>
        </Border>
        <StackPanel Orientation="Horizontal" HorizontalAlignment="Right" Margin="0,22,0,0">
          <Button x:Name="Cancel" Content="Not now" IsCancel="True"/>
          <Button x:Name="Go" Style="{StaticResource Main}" Content="Install" IsDefault="True"/>
        </StackPanel>
      </StackPanel>
      <StackPanel x:Name="Plan" Visibility="Collapsed">
        <TextBlock Text="What does this client need?" FontSize="24" FontWeight="SemiBold"/>
        <TextBlock Style="{StaticResource Quiet}" Margin="0,4,0,14" Text="Tick what you know already, or nothing at all. Myelin and ORC move in; Myelin reads your ticks, asks the rest, recommends a setup with reasons, and has it built when you say yes."/>
        <Border Background="#202638" CornerRadius="8" Padding="16,12" Margin="0,0,0,10"><StackPanel>
          <TextBlock Text="Roles" FontWeight="SemiBold" Margin="0,0,0,8"/><StackPanel x:Name="Roles"/>
        </StackPanel></Border>
        <Border Background="#202638" CornerRadius="8" Padding="16,12" Margin="0,0,0,10"><StackPanel>
          <TextBlock Text="Tools they work with" FontWeight="SemiBold" Margin="0,0,0,8"/><WrapPanel x:Name="Tools"/>
          <TextBlock Style="{StaticResource Quiet}" FontSize="13" Text="Nothing is connected now. You sign in to each tool later, one at a time."/>
        </StackPanel></Border>
        <Border Background="#202638" CornerRadius="8" Padding="16,12" Margin="0,0,0,10"><StackPanel>
          <TextBlock Text="How you will know it works" FontWeight="SemiBold" Margin="0,0,0,8"/><WrapPanel x:Name="Measures"/>
        </StackPanel></Border>
        <Border Background="#202638" CornerRadius="8" Padding="16,12"><StackPanel>
          <TextBlock Text="Where it will run" FontWeight="SemiBold" Margin="0,0,0,8"/><WrapPanel x:Name="Places"/>
        </StackPanel></Border>
        <StackPanel Orientation="Horizontal" HorizontalAlignment="Right" Margin="0,18,0,0">
          <Button x:Name="Before" Content="Back"/>
          <Button x:Name="Build" Style="{StaticResource Main}" Content="Install"/>
        </StackPanel>
      </StackPanel>
      <StackPanel x:Name="Work" Visibility="Collapsed" Margin="0,20,0,30">
        <TextBlock x:Name="Step" FontSize="24" FontWeight="SemiBold"/>
        <TextBlock x:Name="Hint" Style="{StaticResource Quiet}" Margin="0,4,0,20"/>
        <ProgressBar IsIndeterminate="True" Height="8" Foreground="#FFB020" Background="#2A3047" BorderThickness="0"/>
      </StackPanel>
      <StackPanel x:Name="Done" Visibility="Collapsed">
        <TextBlock Text="Your team is ready." FontSize="24" FontWeight="SemiBold"/>
        <TextBlock x:Name="Next" Style="{StaticResource Quiet}" Margin="0,4,0,16" Text="Three small steps and it starts working for you:"/>
        <TextBlock Margin="0,0,0,8" TextWrapping="Wrap" Text="1.  Open Claude Code. If it was open, close it and open it again."/>
        <TextBlock Margin="0,0,0,8" TextWrapping="Wrap" Text="2.  Start a chat in this folder. Your assistant lives there:"/>
        <Border Background="#202638" CornerRadius="8" Padding="14,10" Margin="24,0,0,10"><TextBox x:Name="Room" IsReadOnly="True" Background="Transparent" Foreground="#7FB2FF" BorderThickness="0" FontFamily="Consolas" TextWrapping="Wrap" AutomationProperties.Name="Folder of your assistant"/></Border>
        <TextBlock x:Name="Say" TextWrapping="Wrap" Text="3.  Say what you want, in your own words."/>
        <TextBlock x:Name="PathNote" Style="{StaticResource Quiet}" Margin="0,14,0,0" Visibility="Collapsed"/>
        <StackPanel Orientation="Horizontal" HorizontalAlignment="Right" Margin="0,22,0,0">
          <Button x:Name="Copy" Content="Copy the folder path"/>
          <Button x:Name="Open" Content="Show the folder"/>
          <Button x:Name="Close" Style="{StaticResource Main}" Content="Done"/>
        </StackPanel>
      </StackPanel>
      <StackPanel x:Name="Sorry" Visibility="Collapsed">
        <TextBlock Text="That did not work." FontSize="24" FontWeight="SemiBold"/>
        <TextBlock x:Name="Why" Style="{StaticResource Quiet}" Margin="0,6,0,12"/>
        <TextBox x:Name="Detail" IsReadOnly="True" MaxHeight="180" Padding="10" Background="#202638" Foreground="#F3F4F6" BorderThickness="0" FontFamily="Consolas" FontSize="13" TextWrapping="Wrap" VerticalScrollBarVisibility="Auto" AutomationProperties.Name="Details"/>
        <StackPanel Orientation="Horizontal" HorizontalAlignment="Right" Margin="0,22,0,0">
          <Button x:Name="Back" Content="Back"/>
          <Button x:Name="Leave" Style="{StaticResource Main}" Content="Close"/>
        </StackPanel>
      </StackPanel>
    </Grid>
  </StackPanel>
  </ScrollViewer>
</Window>
'@)

function Get-Part($name) { $window.FindName($name) }

function Show-Page($name) {
  foreach ($page in 'Pick', 'Plan', 'Work', 'Done', 'Sorry') {
    (Get-Part $page).Visibility = if ($page -eq $name) { 'Visible' } else { 'Collapsed' }
  }
  $window.Dispatcher.Invoke([Action] {}, 'Background')
}

function Show-Step($step, $hint) {
  (Get-Part 'Step').Text = $step
  (Get-Part 'Hint').Text = $hint
  Show-Page 'Work'
}

function Show-Sorry($why, $detail) {
  (Get-Part 'Why').Text = $why
  (Get-Part 'Detail').Text = $detail
  (Get-Part 'Detail').Visibility = if ($detail) { 'Visible' } else { 'Collapsed' }
  Show-Page 'Sorry'
}

function Show-Place {
  $there = Test-Path -LiteralPath (Join-Path $script:cortex '.cotx\ledger.db')
  (Get-Part 'Place').Text = $script:cortex
  (Get-Part 'Again').Visibility = if ($there) { 'Visible' } else { 'Collapsed' }
  $word = if ($there) { 'Update' } else { 'Install' }
  (Get-Part 'Build').Content = $word
  (Get-Part 'Go').Content = if ($script:team -eq 'fde') { 'Next' } else { $word }
}

function Get-Picture($x, $y, $width, $height) {
  New-Object Windows.Media.Imaging.CroppedBitmap $script:cave, (New-Object Windows.Int32Rect $x, $y, $width, $height)
}

function Add-Choice($panel, $text) {
  $box = New-Object Windows.Controls.CheckBox
  $box.Content = $text
  $box.Foreground = '#F3F4F6'
  $box.Margin = '0,0,24,8'
  $null = (Get-Part $panel).Children.Add($box)
}

function Get-Ticked($boxes) {
  $ticked = @($boxes | Where-Object IsChecked | ForEach-Object { "- $($_.Content)" })
  if ($ticked) { $ticked -join "`r`n" } else { '- nothing ticked: ask' }
}

function Save-Plan($folder) {
  $file = Join-Path $folder 'setup.md'
  if (Test-Path -LiteralPath $file) { Move-Item -LiteralPath $file (Join-Path $folder "setup-$(Get-Date -Format 'yyyyMMdd-HHmmss').md") }
  $roles = (Get-Part 'Roles').Children | ForEach-Object { $_.Children } | Where-Object { $_ -is [Windows.Controls.CheckBox] }
  $text = '# Ticked at install', '', 'A wish of whoever installed this, not a decision. Nothing below is installed or connected yet.', '',
    '## Roles', (Get-Ticked $roles), '', '## Tools they work with', (Get-Ticked (Get-Part 'Tools').Children), '',
    '## How they will know it works', (Get-Ticked (Get-Part 'Measures').Children), '', '## Where it will run', (Get-Ticked (Get-Part 'Places').Children), ''
  [IO.File]::WriteAllText($file, ($text -join "`r`n"))
}

function Add-ToPath($folder) {
  $key = [Microsoft.Win32.Registry]::CurrentUser.OpenSubKey('Environment', $true)
  $path = [string]$key.GetValue('Path', '', 'DoNotExpandEnvironmentNames')
  if (($path -split ';') -notcontains $folder) {
    $key.SetValue('Path', ($path.TrimEnd(';') + ';' + $folder).TrimStart(';'), 'ExpandString')
    [Environment]::SetEnvironmentVariable('COTX_FOLDER', $null, 'User')
  }
  $key.Close()
}

function Install-Team($program) {
  Show-Step 'Moving your team in...' 'This takes a moment.'
  $cotx = Join-Path $script:cortex '.cotx'
  try {
    foreach ($part in 'praxis', 'skills') {
      New-Item -ItemType Directory -Force (Join-Path $cotx $part) | Out-Null
      Copy-Item -Recurse -Force (Join-Path $source "$part\*") (Join-Path $cotx $part)
    }
    Copy-Item -Force -LiteralPath $program (Join-Path $cotx 'cotx.exe')
  } catch {
    return Show-Sorry 'A file could not be copied. If Cortex chats are open, close them and try again.' $_.Exception.Message
  }
  $start = New-Object Diagnostics.ProcessStartInfo (Join-Path $cotx 'cotx.exe'), "init $($script:team)"
  $start.UseShellExecute = $false
  $start.CreateNoWindow = $true
  $start.RedirectStandardError = $true
  $start.RedirectStandardOutput = $true
  $start.WorkingDirectory = $script:cortex
  try {
    $init = [Diagnostics.Process]::Start($start)
  } catch {
    return Show-Sorry 'Windows did not let the program start.' $_.Exception.Message
  }
  $trouble = $init.StandardError.ReadToEndAsync()
  $said = $init.StandardOutput.ReadToEnd()
  $init.WaitForExit()
  if ($init.ExitCode -ne 0) { return Show-Sorry 'The rooms could not be made.' ($trouble.Result + $said) }
  if ($script:team -eq 'fde') {
    try { Save-Plan (Join-Path $script:cortex 'projects\myelin') } catch { return Show-Sorry 'Your ticks could not be saved. The rooms are there; Myelin will ask you instead.' $_.Exception.Message }
  }
  (Get-Part 'Say').Text = if ($script:team -eq 'fde') { '3.  Say "Set up this client". Myelin asks, recommends, and has it built when you say yes.' } else { '3.  Say what you want, in your own words.' }
  $note = "The chats call cotx by name. Add this folder to your Path yourself: $cotx"
  if ((Get-Part 'OnPath').IsChecked) {
    try { Add-ToPath $cotx; $note = '' } catch { $note = "Your Path could not be changed. $note" }
  }
  (Get-Part 'PathNote').Text = $note
  (Get-Part 'PathNote').Visibility = if ($note) { 'Visible' } else { 'Collapsed' }
  (Get-Part 'Room').Text = Join-Path $script:cortex 'projects\myelin'
  Show-Page 'Done'
}

function Start-Build {
  $cargo = Get-Command cargo -ErrorAction SilentlyContinue | Select-Object -First 1 -ExpandProperty Source
  $usual = Join-Path $env:USERPROFILE '.cargo\bin\cargo.exe'
  if (-not $cargo -and (Test-Path $usual)) { $cargo = $usual }
  if (-not $cargo) {
    return Show-Sorry 'The program is not in this folder, and Rust is not here to build it. The easy way: get the zip from the Releases page, it has the program inside.' "https://github.com/cortex-factorial/cortex/releases`r`nOr install Rust from https://rustup.rs and start this again."
  }
  Show-Step 'Building the program...' 'The first time takes a few minutes. You can do something else meanwhile.'
  $script:build = Start-Process $cargo 'build --release --target-dir target' -WorkingDirectory $source -WindowStyle Hidden -RedirectStandardError $log -RedirectStandardOutput "$log.out" -PassThru
  $null = $script:build.Handle
  $timer.Start()
}

$timer = New-Object Windows.Threading.DispatcherTimer
$timer.Interval = [TimeSpan]::FromMilliseconds(400)
$timer.Add_Tick({
  if (-not $script:build.HasExited) { return }
  $timer.Stop()
  if ($script:build.ExitCode -eq 0) { Install-Team (Join-Path $source 'target\release\cotx.exe') }
  else { Show-Sorry 'The program could not be built.' ((Get-Content $log -Tail 30) -join "`r`n") }
  $script:build = $null
})

$script:cave = New-Object Windows.Media.Imaging.BitmapImage
$script:cave.BeginInit()
$script:cave.CacheOption = 'OnLoad'
$script:cave.UriSource = New-Object Uri (Join-Path $source 'art\hero.jpg')
$script:cave.EndInit()
$window.Icon = New-Object Windows.Media.Imaging.BitmapImage (New-Object Uri (Join-Path $source 'art\icon.png'))
(Get-Part 'Hero').Source = Get-Picture 0 34 1200 214
(Get-Part 'SoftwareArt').Source = Get-Picture 738 556 280 160
(Get-Part 'AccountingArt').Source = Get-Picture 126 560 280 160
(Get-Part 'WebArt').Source = Get-Picture 860 241 210 120
(Get-Part 'OwnArt').Source = Get-Picture 14 118 210 120

(Get-Part 'Software').Add_Checked({ $script:team = 'software-house'; Show-Place })
(Get-Part 'Accounting').Add_Checked({ $script:team = 'accounting-office'; Show-Place })
(Get-Part 'Web').Add_Checked({ $script:team = 'web-studio'; Show-Place })
(Get-Part 'Own').Add_Checked({ $script:team = 'fde'; Show-Place })
Get-ChildItem -Directory (Join-Path $source 'praxis\departments') | Where-Object { $_.Name -notin 'core', 'myelin', 'orc', 'setup' } | ForEach-Object {
  $line = New-Object Windows.Controls.WrapPanel
  $title = New-Object Windows.Controls.TextBlock
  $title.Text = $_.Name.Substring(0, 1).ToUpper() + $_.Name.Substring(1)
  $title.Foreground = '#B8C0D0'
  $title.Width = 110
  $null = $line.Children.Add($title)
  foreach ($room in (Get-Content -Raw -Encoding UTF8 (Join-Path $_.FullName 'agent.json') | ConvertFrom-Json).rooms) {
    $box = New-Object Windows.Controls.CheckBox
    $box.Content = "$($room.name) ($($room.id))"
    $box.ToolTip = $room.does -join "`r`n"
    $box.Foreground = '#F3F4F6'
    $box.Margin = '0,0,24,8'
    $null = $line.Children.Add($box)
  }
  $null = (Get-Part 'Roles').Children.Add($line)
}
foreach ($tool in 'Mail', 'Calendar', 'Shared files', 'Task board', 'Team chat', 'Accounting program', 'Code host', 'Build and release', 'Database', 'Design files', 'A program of their own') { Add-Choice 'Tools' $tool }
foreach ($measure in 'Past jobs with a known right answer', 'Time for a job', 'How often work is sent back', 'Tokens for a job', 'What must never happen') { Add-Choice 'Measures' $measure }
foreach ($place in 'Built here, moved to the client later', "On one computer of the client", 'On several computers', 'Files must stay in their office') { Add-Choice 'Places' $place }
(Get-Part 'Change').Add_Click({
  $dialog = New-Object Windows.Forms.FolderBrowserDialog
  $dialog.Description = 'Where should Cortex live? It gets its own "cortex" folder there.'
  if ($dialog.ShowDialog() -eq 'OK') {
    $picked = $dialog.SelectedPath
    $itself = (Test-Path -LiteralPath (Join-Path $picked '.cotx')) -or (Split-Path $picked -Leaf) -eq 'cortex'
    $script:cortex = if ($itself) { $picked } else { Join-Path $picked 'cortex' }
    Show-Place
  }
})
function Start-Install {
  $ready = Join-Path $source 'cotx.exe'
  if (Test-Path -LiteralPath $ready) { Install-Team $ready } else { Start-Build }
}
(Get-Part 'Go').Add_Click({ if ($script:team -eq 'fde') { Show-Page 'Plan' } else { Start-Install } })
(Get-Part 'Build').Add_Click({ Start-Install })
(Get-Part 'Before').Add_Click({ Show-Page 'Pick' })
(Get-Part 'Cancel').Add_Click({ $window.Close() })
(Get-Part 'Close').Add_Click({ $window.Close() })
(Get-Part 'Leave').Add_Click({ $window.Close() })
(Get-Part 'Back').Add_Click({ Show-Place; Show-Page 'Pick' })
(Get-Part 'Copy').Add_Click({ [Windows.Clipboard]::SetText((Get-Part 'Room').Text); (Get-Part 'Copy').Content = 'Copied' })
(Get-Part 'Open').Add_Click({ Start-Process explorer.exe "`"$((Get-Part 'Room').Text)`"" })
$window.Add_Closing({ if ($script:build -and -not $script:build.HasExited) { $timer.Stop(); taskkill /t /f /pid $script:build.Id | Out-Null } })

$window.MaxHeight = [Windows.SystemParameters]::WorkArea.Height
$window.Add_SizeChanged({
  $area = [Windows.SystemParameters]::WorkArea
  if ($window.Top + $window.ActualHeight -gt $area.Bottom) { $window.Top = [Math]::Max($area.Top, $area.Bottom - $window.ActualHeight) }
})

Show-Place
$null = $window.ShowDialog()
