require 'aruba/cucumber'

Aruba.configure do |config|
  config.exit_timeout = 5 * 60
end

Before do
  set_environment_variable 'HOME', ENV['HOME']
end
