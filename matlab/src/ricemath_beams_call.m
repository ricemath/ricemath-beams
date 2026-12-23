function [r, err] = ricemath_beams_call(name, varargin)
    % RICEMATH_BEAMS_CALL  Convert real numeric inputs and call the MEX gateway.
    %   r = ricemath_beams_call(name, inputs...); single selects the _f32 export.
    %   Errors: ricemath:beams:argument or ricemath:beams:<C kind name> with detail.
    %   Copyright (c) 2026 Kevin J. Rice
    for k = 1:numel(varargin)
        x = varargin{k};
        if ~(isnumeric(x) || islogical(x)) || ~isreal(x)
            if isstruct(x)
                [r, err] = ricemath_beams_uncertain(name, varargin{:});
                if ~isempty(err) && nargout < 2
                    error(['ricemath:beams:' err.kind_name], '%s: %s', err.field, err.reason);
                end
                return
            end
            error('ricemath:beams:argument', 'input %d must be a real numeric array', k);
        end
        if ~isa(x, 'single')
            varargin{k} = double(x);
        end
    end
    [r, err] = ricemath_beams_mex(name, varargin{:});
    if ~isempty(err)
        switch err.kind_name
            case 'invalid_input'
                err.message = ['invalid input ' err.field ': ' err.reason];
            case 'length_mismatch'
                err.message = sprintf('slice %s has length %u, needed is %u', ...
                                      err.field, err.found, err.expected);
            case 'no_value'
                err.message = ['no value: ' err.reason];
            otherwise
                err.message = err.reason;
        end
        if nargout < 2
            error(['ricemath:beams:' err.kind_name], '%s', err.message);
        end
    end
end
