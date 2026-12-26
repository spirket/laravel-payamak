// Package payamak sends text messages from Laravel Go through Iranian
// providers: Kavenegar, sms.ir, Melipayamak, Farapayamak, FarazSMS, Payam
// Resan, NikSMS, Ghasedak, Magfa, IPPanel, Asanak, Amoot, MsgWay, Najva,
// Mediana, and Raygan SMS.
//
//	receipt, err := payamak.To("09121234567").Send(ctx, "سفارش شما ارسال شد.")
//	receipt, err := payamak.To("09121234567").Template(ctx, "login", payamak.Vars{"code": "1234"})
//
// List [New] in laravel.Options.Packages, and choose the provider with
// PAYAMAK_PROVIDER. With PAYAMAK_FAILOVER, a message that a provider refuses
// goes through the next one. A message that may have been sent already, such as
// after a timeout, isn't sent again unless [Config.AllowDuplicates] is on.
package payamak
