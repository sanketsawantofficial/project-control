# limit=60
Words -all | ? { $_ -match "Remove|1475,|14[67]\d,\d+ " } | select -First 20; foreach($e in All (App).Id){ $c=$e.Current; $r=$c.BoundingRectangle; if($r.X -gt 1440 -and $r.Y -gt 300 -and $r.Y -lt 700){ "$($c.ControlType.ProgrammaticName) [$($c.Name)] $([int]$r.X),$([int]$r.Y) $([int]$r.Width)x$([int]$r.Height) help=[$($c.HelpText)]" } }
